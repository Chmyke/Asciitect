//! The pencil and the eraser stroke the footprint of their own tip, through the same path as a
//! one-cell stroke: symmetry, masks, one undo step per stroke.

use std::collections::BTreeSet;
use std::time::Instant;

use asciitect_core::{
    Brush, BrushTip, Button, Cell, CellShape, Channel, ColorId, Document, Font, GlyphId, Ink,
    Mirror, Session, TipShape, Tool, footprint,
};

const HASH: GlyphId = GlyphId(35);
const SLASH: GlyphId = GlyphId(47);

/// A `cols` by `rows` drawing of 8 x 16 pixel cells with a `#` and a `/` glyph, the pencil in
/// hand with the `#` brush.
fn drawing(cols: u32, rows: u32) -> Session {
    drawing_of(cols, rows, Cell::EMPTY)
}

/// Like `drawing`, with every cell holding `fill`.
fn drawing_of(cols: u32, rows: u32, fill: Cell) -> Session {
    let mut font = Font::new(8, 16).unwrap();
    font.insert(HASH, Some('#'), vec![true; 128]).unwrap();
    font.insert(SLASH, Some('/'), vec![true; 128]).unwrap();
    let mut doc = Document::new(cols, rows, font).unwrap();
    for y in 0..rows as i32 {
        for x in 0..cols as i32 {
            doc.cel_mut(0, 0).unwrap().set(x, y, fill);
        }
    }
    let mut session = Session::new(doc);
    session.set_tool(Tool::Pencil);
    session.brush = Brush {
        glyph: Some(HASH),
        fg: ColorId(1),
        bg: None,
    };
    session
}

/// Every cell of the first layer and the current frame, row by row.
fn grid(session: &Session) -> Vec<Cell> {
    session
        .doc()
        .cel(0, session.frame())
        .unwrap()
        .cells()
        .to_vec()
}

/// The cells of the current frame that are not empty.
fn painted(session: &Session) -> BTreeSet<(i32, i32)> {
    let cols = session.doc().cols() as usize;
    grid(session)
        .iter()
        .enumerate()
        .filter(|(_, cell)| !cell.is_empty())
        .map(|(index, _)| ((index % cols) as i32, (index / cols) as i32))
        .collect()
}

/// The cell at (`x`, `y`) of the current frame.
fn cell(session: &Session, x: i32, y: i32) -> Cell {
    session
        .doc()
        .cel(0, session.frame())
        .unwrap()
        .get(x, y)
        .unwrap()
}

/// The footprint of `tip` on the cells of `session`, moved to (`x`, `y`).
fn footprint_at(session: &Session, tip: BrushTip, x: i32, y: i32) -> BTreeSet<(i32, i32)> {
    footprint(tip, session.doc().geometry())
        .into_iter()
        .map(|(dx, dy)| (x + dx, y + dy))
        .collect()
}

fn round(size: u8) -> BrushTip {
    BrushTip::new(TipShape::Round, size)
}

fn square(size: u8) -> BrushTip {
    BrushTip::new(TipShape::Square, size)
}

/// How many undos take the drawing back to nothing more to undo.
fn undo_steps(session: &mut Session) -> usize {
    let mut steps = 0;
    while session.can_undo() {
        session.undo();
        steps += 1;
    }
    steps
}

/// A diagonal stroke from (2, 2) to (12, 8) in three segments.
fn diagonal(session: &mut Session) {
    session.pointer_down(2, 2);
    session.pointer_drag(6, 5);
    session.pointer_drag(9, 9);
    session.pointer_drag(12, 8);
    session.pointer_up(12, 8);
}

#[test]
fn size_one_strokes_write_what_they_wrote_before() {
    let mut plain = drawing(20, 12);
    diagonal(&mut plain);
    let expected = grid(&plain);
    assert_eq!(undo_steps(&mut plain), 1);
    for shape in TipShape::ALL {
        let mut tipped = drawing(20, 12);
        assert!(tipped.set_tip(Tool::Pencil, BrushTip::new(shape, 1)));
        diagonal(&mut tipped);
        assert_eq!(grid(&tipped), expected, "{shape:?}");
        assert_eq!(undo_steps(&mut tipped), 1, "{shape:?}");
    }
}

#[test]
fn a_round_seven_press_writes_its_footprint() {
    let mut s = drawing(40, 20);
    assert!(s.set_tip(Tool::Pencil, round(7)));
    s.pointer_down(10, 5);
    s.pointer_up(10, 5);
    let expected = footprint_at(&s, round(7), 10, 5);
    assert_eq!(expected.len(), 24);
    assert_eq!(painted(&s), expected);
}

#[test]
fn a_drag_is_one_undo_step_at_any_size() {
    let mut s = drawing(60, 40);
    let before = grid(&s);
    assert!(s.set_tip(Tool::Pencil, round(20)));
    s.pointer_down(5, 5);
    for step in 1..=30 {
        s.pointer_drag(5 + step, 5 + step / 2);
    }
    s.pointer_up(35, 20);
    assert_ne!(grid(&s), before);
    s.undo();
    assert_eq!(grid(&s), before);
    assert!(!s.can_undo());
}

/// A full cell: a `/` in color 2 on a background of color 3.
fn full() -> Cell {
    Cell {
        ink: Some(Ink {
            glyph: SLASH,
            fg: ColorId(2),
        }),
        bg: Some(ColorId(3)),
    }
}

#[test]
fn the_eraser_has_its_own_tip() {
    let mut s = drawing_of(40, 20, full());
    assert!(s.set_tip(Tool::Pencil, round(7)));
    assert!(s.set_tip(Tool::Eraser, square(3)));
    s.set_tool(Tool::Eraser);
    s.pointer_down(10, 5);
    s.pointer_up(10, 5);
    let erased: BTreeSet<(i32, i32)> = (0..40)
        .flat_map(|x| (0..20).map(move |y| (x, y)))
        .filter(|&(x, y)| cell(&s, x, y).is_empty())
        .collect();
    let expected = footprint_at(&s, square(3), 10, 5);
    assert_eq!(expected.len(), 6, "3 columns by 2 rows on 8 x 16 cells");
    assert_eq!(erased, expected);
}

#[test]
fn the_right_button_uses_the_tip_of_its_tool() {
    let mut s = drawing_of(40, 20, full());
    assert!(s.set_tip(Tool::Eraser, square(3)));
    assert!(s.set_tip(Tool::Pencil, round(7)));
    // The eraser is on the right by default.
    s.pointer_down_by(Button::Right, 10, 5);
    s.pointer_up_by(Button::Right, 10, 5);
    let blank = |s: &Session| -> BTreeSet<(i32, i32)> {
        (0..40)
            .flat_map(|x| (0..20).map(move |y| (x, y)))
            .filter(|&(x, y)| cell(s, x, y).is_empty())
            .collect()
    };
    assert_eq!(blank(&s), footprint_at(&s, square(3), 10, 5));

    let mut s = drawing(40, 20);
    assert!(s.set_tip(Tool::Pencil, round(7)));
    assert!(s.set_right_tool(Tool::Pencil));
    s.set_tool(Tool::Rect);
    s.pointer_down_by(Button::Right, 10, 5);
    s.pointer_up_by(Button::Right, 10, 5);
    assert_eq!(painted(&s), footprint_at(&s, round(7), 10, 5));
}

#[test]
fn the_eraser_refuses_color_only_at_any_size() {
    let mut s = drawing_of(40, 20, full());
    assert!(s.toggle_channel(Channel::Glyph));
    assert!(s.toggle_channel(Channel::Background));
    assert!(s.set_tip(Tool::Eraser, round(7)));
    s.set_tool(Tool::Eraser);
    let before = grid(&s);
    s.pointer_down(10, 5);
    s.pointer_drag(14, 6);
    s.pointer_up(14, 6);
    assert_eq!(grid(&s), before);
    assert!(s.erased_nothing());
}

#[test]
fn masks_apply_to_every_cell_of_the_footprint() {
    let mut s = drawing_of(40, 20, full());
    assert!(s.toggle_channel(Channel::Glyph));
    assert!(s.toggle_channel(Channel::Background));
    s.brush.fg = ColorId(4);
    assert!(s.set_tip(Tool::Pencil, round(7)));
    s.pointer_down(10, 5);
    s.pointer_up(10, 5);
    let touched = footprint_at(&s, round(7), 10, 5);
    assert_eq!(touched.len(), 24);
    for y in 0..20 {
        for x in 0..40 {
            let found = cell(&s, x, y);
            if touched.contains(&(x, y)) {
                let ink = found.ink.unwrap();
                assert_eq!((ink.glyph, ink.fg), (SLASH, ColorId(4)), "({x}, {y})");
                assert_eq!(found.bg, full().bg);
            } else {
                assert_eq!(found, full(), "({x}, {y})");
            }
        }
    }
}

/// The glyph of the cell at (`x`, `y`).
fn glyph_at(s: &Session, x: i32, y: i32) -> Option<GlyphId> {
    cell(s, x, y).ink.map(|ink| ink.glyph)
}

#[test]
fn a_footprint_across_the_mirror_axis_is_written_once_per_cell() {
    // A `/` turns to a `\` in the copy across the axis.
    let mut font = Font::new(8, 16).unwrap();
    for ch in ['/', '\\'] {
        font.insert(GlyphId(ch as u32), Some(ch), vec![true; 128])
            .unwrap();
    }
    let mut s = Session::new(Document::new(40, 12, font).unwrap());
    assert!(s.set_mirror(Mirror::OFF.with_vertical(true, 40)));
    s.set_tool(Tool::Pencil);
    s.brush.glyph = Some(SLASH);
    assert!(s.set_tip(Tool::Pencil, round(7)));
    s.pointer_down(10, 5);
    s.pointer_drag(19, 5);
    let backslash = GlyphId('\\' as u32);

    let mirror = s.mirror();
    let itself: BTreeSet<(i32, i32)> = (10..=19)
        .flat_map(|x| footprint_at(&s, round(7), x, 5))
        .collect();
    let reflected: BTreeSet<(i32, i32)> = itself
        .iter()
        .map(|&cell| (mirror.vertical.unwrap() as i32 - 1 - cell.0, cell.1))
        .collect();
    for y in 0..12 {
        for x in 0..40 {
            let expected = match (itself.contains(&(x, y)), reflected.contains(&(x, y))) {
                (false, false) => None,
                (true, false) => Some(SLASH),
                (false, true) => Some(backslash),
                // Both copies reach it: the owner, on the side of the press, writes it.
                (true, true) => Some(if x < 20 { SLASH } else { backslash }),
            };
            assert_eq!(glyph_at(&s, x, y), expected, "({x}, {y})");
        }
    }

    for (at, reflection) in s.hover_copies((19, 5)) {
        let written = glyph_at(&s, at.0, at.1);
        let turned = if reflection == asciitect_core::Reflection::Itself {
            SLASH
        } else {
            backslash
        };
        assert_eq!(written, Some(turned), "{at:?}");
    }
    assert!(!s.hover_copies((19, 5)).is_empty());
    s.pointer_up(19, 5);
    assert_eq!(undo_steps(&mut s), 2, "the axis, then the stroke");
}

#[test]
fn a_stroke_past_the_edge_writes_only_inside() {
    let mut s = drawing(20, 8);
    // An off-center axis: the reflection of a cell left of the canvas lands inside it.
    assert!(s.set_mirror(Mirror::OFF.with_vertical(true, 8)));
    assert!(s.set_tip(Tool::Pencil, round(7)));
    s.pointer_down(0, 0);
    s.pointer_up(0, 0);
    let mut expected = BTreeSet::new();
    for (dx, dy) in footprint(round(7), s.doc().geometry()) {
        for x in [dx, 7 - dx] {
            if (0..20).contains(&x) && (0..8).contains(&dy) {
                expected.insert((x, dy));
            }
        }
    }
    assert!(expected.iter().any(|&(x, _)| x >= 8), "a reflection landed");
    assert_eq!(painted(&s), expected);

    let mut corner = drawing(20, 8);
    assert!(corner.set_tip(Tool::Pencil, round(7)));
    corner.pointer_down(19, 7);
    corner.pointer_up(19, 7);
    let inside: BTreeSet<(i32, i32)> = footprint_at(&corner, round(7), 19, 7)
        .into_iter()
        .filter(|&(x, y)| x < 20 && y < 8)
        .collect();
    assert_eq!(painted(&corner), inside);
}

#[test]
fn the_next_footprint_follows_the_geometry() {
    let mut s = drawing(40, 20);
    assert!(s.set_tip(Tool::Pencil, round(7)));
    s.pointer_down(10, 5);
    s.pointer_up(10, 5);
    let first = grid(&s);
    let first_cells = footprint_at(&s, round(7), 10, 5);
    assert_eq!(painted(&s), first_cells);

    assert!(s.set_cell_shape(CellShape::Square));
    s.pointer_down(25, 10);
    s.pointer_up(25, 10);
    let squared = footprint_at(&s, round(7), 25, 10);
    let native = footprint(
        round(7),
        asciitect_core::CellGeometry::new(8, 16, CellShape::Native),
    );
    assert_ne!(
        squared.len(),
        native.len(),
        "square cells give another footprint"
    );
    let mut both = first_cells;
    both.extend(squared);
    assert_eq!(painted(&s), both);

    s.undo();
    s.undo();
    assert_eq!(grid(&s), first, "the first stroke is unchanged");
    s.undo();
    assert!(painted(&s).is_empty());
}

#[test]
fn a_size_change_mid_stroke_takes_the_next_point() {
    let mut s = drawing(40, 20);
    s.pointer_down(5, 5);
    assert_eq!(painted(&s).len(), 1);
    assert!(s.set_tip(Tool::Pencil, round(7)));
    assert_eq!(painted(&s).len(), 1, "setting a tip writes nothing");
    s.pointer_drag(15, 5);
    s.pointer_up(15, 5);
    assert!(painted(&s).contains(&(15, 3)) || painted(&s).contains(&(15, 4)));
    assert!(painted(&s).len() > 11);
    assert_eq!(undo_steps(&mut s), 1);
    assert!(painted(&s).is_empty());
}

#[test]
fn tip_tool_follows_left_then_right() {
    let mut s = drawing(10, 10);
    s.set_tool(Tool::Pencil);
    assert_eq!(s.tip_tool(), Some(Tool::Pencil));
    s.set_tool(Tool::Eraser);
    assert_eq!(s.tip_tool(), Some(Tool::Eraser));
    s.set_tool(Tool::Rect);
    assert!(s.set_right_tool(Tool::Eraser));
    assert_eq!(s.tip_tool(), Some(Tool::Eraser));
    assert!(s.set_right_tool(Tool::Picker));
    assert_eq!(s.tip_tool(), None);
    assert!(!s.set_tip(Tool::Rect, round(5)));
    assert_eq!(s.tip(Tool::Rect), None);
    assert_eq!(s.tip(Tool::Pencil), Some(BrushTip::default()));
}

#[test]
fn hover_shows_the_footprint_of_the_tip_tool() {
    let mut s = drawing(40, 20);
    assert!(s.set_tip(Tool::Pencil, round(7)));
    let cells: BTreeSet<(i32, i32)> = s.hover_copies((10, 5)).iter().map(|&(c, _)| c).collect();
    assert_eq!(cells, footprint_at(&s, round(7), 10, 5));
    s.set_tool(Tool::Rect);
    s.set_right_tool(Tool::Picker);
    assert_eq!(s.hover_copies((10, 5)).len(), 1);
}

/// Wide strokes must stay interactive: round 20, four copies, a diagonal segment of 40 cells.
#[test]
#[cfg_attr(debug_assertions, ignore = "timed in release builds only")]
fn a_wide_segment_is_fast() {
    let mut s = drawing(120, 80);
    assert!(
        s.set_mirror(
            Mirror::OFF
                .with_vertical(true, 120)
                .with_horizontal(true, 80)
        )
    );
    assert!(s.set_tip(Tool::Pencil, round(20)));
    s.pointer_down(10, 10);
    let start = Instant::now();
    s.pointer_drag(50, 50);
    let took = start.elapsed();
    s.pointer_up(50, 50);
    assert!(took.as_millis() < 4, "took {took:?}");
}
