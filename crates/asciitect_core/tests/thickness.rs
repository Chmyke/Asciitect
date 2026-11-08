//! The thickness of Rectangle and Ellipse: counted like a square tip, one by default, a
//! setting outside the history.

use std::collections::BTreeSet;

use asciitect_core::{
    BrushTip, Document, Font, GlyphId, Mirror, Session, TipShape, Tool, ellipse_cells,
    filled_ellipse_cells, filled_rect_cells, footprint, line_cells, rect_cells,
    thick_ellipse_cells, thick_rect_cells,
};

/// A `cols` by `rows` drawing whose font has `#` and cells of `cell_w` by `cell_h` pixels, with
/// `tool` and a `#` brush.
fn drawing(cols: u32, rows: u32, cell_w: u32, cell_h: u32, tool: Tool) -> Session {
    let mut font = Font::new(cell_w, cell_h).unwrap();
    let bits = vec![true; (cell_w * cell_h) as usize];
    font.insert(GlyphId('#' as u32), Some('#'), bits).unwrap();
    let mut s = Session::new(Document::new(cols, rows, font).unwrap());
    s.set_tool(tool);
    s.brush.glyph = Some(GlyphId('#' as u32));
    s
}

fn drag(s: &mut Session, from: (i32, i32), to: (i32, i32)) {
    s.pointer_down(from.0, from.1);
    s.pointer_drag(to.0, to.1);
    s.pointer_up(to.0, to.1);
}

/// The cells of the first layer and frame that hold a glyph.
fn painted(s: &Session) -> BTreeSet<(i32, i32)> {
    let grid = s.doc().cel(0, 0).unwrap();
    let mut cells = BTreeSet::new();
    for y in 0..grid.rows() as i32 {
        for x in 0..grid.cols() as i32 {
            if grid.get(x, y).unwrap().ink.is_some() {
                cells.insert((x, y));
            }
        }
    }
    cells
}

/// `cells` kept to a `cols` by `rows` canvas.
fn on_canvas(
    cells: impl IntoIterator<Item = (i32, i32)>,
    cols: u32,
    rows: u32,
) -> BTreeSet<(i32, i32)> {
    cells
        .into_iter()
        .filter(|&(x, y)| x >= 0 && y >= 0 && x < cols as i32 && y < rows as i32)
        .collect()
}

/// The columns and rows of a thickness `t` on cells of `w` by `h` pixels, worked out apart from
/// the code: `t` cells along the longer side of the cell, the nearest whole number of cells
/// covering the same distance along the other, at least one.
fn extent(t: u32, w: u32, h: u32) -> (u32, u32) {
    let other =
        |short: u32, long: u32| ((f64::from(t * short) / f64::from(long)).round() as u32).max(1);
    if w <= h {
        (t, other(w, h))
    } else {
        (other(h, w), t)
    }
}

#[test]
fn the_thickness_is_one_by_default_and_kept_in_bounds() {
    let mut s = drawing(4, 4, 8, 8, Tool::Rect);
    assert_eq!(s.thickness(), 1);
    s.set_thickness(0);
    assert_eq!(s.thickness(), 1);
    s.set_thickness(99);
    assert_eq!(s.thickness(), 20);
    s.set_thickness(7);
    assert_eq!(s.thickness(), 7);
}

#[test]
fn a_thick_rect_on_tall_cells_is_three_columns_and_two_rows() {
    let mut s = drawing(12, 12, 8, 16, Tool::Rect);
    s.set_thickness(3);
    drag(&mut s, (0, 0), (9, 9));
    let expected: BTreeSet<_> = (0..=9)
        .flat_map(|y| (0..=9).map(move |x| (x, y)))
        .filter(|&(x, y)| !(3..=6).contains(&x) || !(2..=7).contains(&y))
        .collect();
    assert_eq!(painted(&s), expected);
}

#[test]
fn a_thick_rect_on_square_cells_is_three_by_three() {
    let mut s = drawing(12, 12, 8, 8, Tool::Rect);
    s.set_thickness(3);
    drag(&mut s, (0, 0), (9, 9));
    let expected: BTreeSet<_> = (0..=9)
        .flat_map(|y| (0..=9).map(move |x| (x, y)))
        .filter(|&(x, y)| !(3..=6).contains(&x) || !(3..=6).contains(&y))
        .collect();
    assert_eq!(painted(&s), expected);
}

#[test]
fn rect_and_ellipse_follow_the_thickness_on_both_cell_shapes() {
    for (w, h) in [(8, 8), (8, 16)] {
        for t in [1u8, 2, 3, 20] {
            let (cols, rows) = extent(u32::from(t), w, h);
            for (tool, a, b) in [
                (Tool::Rect, (1, 2), (16, 11)),
                (Tool::Ellipse, (1, 2), (16, 11)),
                (Tool::Rect, (14, 13), (3, 3)),
                (Tool::Ellipse, (17, 13), (0, 0)),
            ] {
                let mut s = drawing(20, 16, w, h, tool);
                s.set_thickness(t);
                drag(&mut s, a, b);
                let cells = match tool {
                    Tool::Rect => thick_rect_cells(a, b, cols, rows),
                    _ => thick_ellipse_cells(a, b, cols, rows),
                };
                assert_eq!(
                    painted(&s),
                    on_canvas(cells, 20, 16),
                    "{tool:?} {t} on {w}x{h}"
                );
            }
        }
    }
}

#[test]
fn a_straight_pencil_stroke_is_its_round_tip_along_the_line() {
    for (w, h) in [(8, 8), (8, 16)] {
        for t in [1u8, 2, 3, 20] {
            let mut s = drawing(30, 20, w, h, Tool::Pencil);
            assert!(s.set_tip(Tool::Pencil, BrushTip::new(TipShape::Round, t)));
            let (a, b) = ((2, 3), (25, 14));
            drag(&mut s, a, a);
            s.set_straight_strokes(true);
            drag(&mut s, b, b);
            let tip = footprint(BrushTip::new(TipShape::Round, t), s.doc().geometry());
            let expected = line_cells(a, b)
                .into_iter()
                .flat_map(|(x, y)| tip.iter().map(move |&(dx, dy)| (x + dx, y + dy)));
            assert_eq!(painted(&s), on_canvas(expected, 30, 20), "{t} on {w}x{h}");
        }
    }
}

#[test]
fn filled_ignores_thickness() {
    for tool in [Tool::Rect, Tool::Ellipse] {
        let mut s = drawing(12, 10, 8, 16, tool);
        s.filled = true;
        s.set_thickness(5);
        drag(&mut s, (1, 1), (10, 8));
        let expected = match tool {
            Tool::Rect => filled_rect_cells((1, 1), (10, 8)),
            _ => filled_ellipse_cells((1, 1), (10, 8)),
        };
        assert_eq!(painted(&s), on_canvas(expected, 12, 10), "{tool:?}");
    }
}

#[test]
fn thickness_one_changes_nothing() {
    let (a, b) = ((1, 1), (7, 5));
    for mirrored in [false, true] {
        for tool in [Tool::Rect, Tool::Ellipse] {
            let mut s = drawing(20, 8, 8, 16, tool);
            if mirrored {
                assert!(s.set_mirror(Mirror::OFF.with_vertical(true, 20)));
            }
            s.set_thickness(1);
            drag(&mut s, a, b);
            let cells = match tool {
                Tool::Rect => rect_cells(a, b),
                _ => ellipse_cells(a, b),
            };
            let reflected: Vec<_> = if mirrored {
                cells.iter().map(|&(x, y)| (19 - x, y)).collect()
            } else {
                Vec::new()
            };
            let expected = on_canvas(cells.into_iter().chain(reflected), 20, 8);
            assert_eq!(painted(&s), expected, "{tool:?} mirrored {mirrored}");
        }
    }
}

#[test]
fn a_thick_shape_is_mirrored_whole() {
    for tool in [Tool::Rect, Tool::Ellipse] {
        let mut s = drawing(24, 10, 8, 8, tool);
        assert!(s.set_mirror(Mirror::OFF.with_vertical(true, 24)));
        s.set_thickness(3);
        drag(&mut s, (1, 1), (9, 8));
        let cells = painted(&s);
        assert!(cells.len() > 20, "{tool:?}");
        for &(x, y) in &cells {
            assert!(cells.contains(&(23 - x, y)), "{tool:?} ({x}, {y})");
        }
    }
}

#[test]
fn thickness_is_not_an_undo_step() {
    let mut s = drawing(8, 8, 8, 8, Tool::Rect);
    s.set_thickness(4);
    assert!(!s.can_undo());
    drag(&mut s, (0, 0), (7, 7));
    s.set_thickness(2);
    s.undo();
    assert!(painted(&s).is_empty());
    assert!(!s.can_undo());
    assert_eq!(s.thickness(), 2);
}

#[test]
fn a_shape_in_progress_takes_the_thickness_and_previews_what_it_writes() {
    for tool in [Tool::Rect, Tool::Ellipse] {
        let mut s = drawing(20, 14, 8, 16, tool);
        assert!(s.set_mirror(Mirror::OFF.with_vertical(true, 20)));
        s.pointer_down(1, 1);
        s.pointer_drag(12, 11);
        s.set_thickness(3);
        let shown = on_canvas(s.preview().into_iter().map(|(cell, _)| cell), 20, 14);
        s.pointer_up(12, 11);
        assert_eq!(painted(&s), shown, "{tool:?}");
        assert!(shown.len() > 40, "{tool:?}");
    }
}

#[test]
fn the_shape_tool_is_the_subject_of_the_brush_group() {
    let mut s = drawing(4, 4, 8, 8, Tool::Rect);
    s.set_right_tool(Tool::Eraser);
    assert_eq!(s.shape_tool(), Some(Tool::Rect));
    for tool in [Tool::Ellipse, Tool::Rect] {
        s.set_tool(tool);
        assert_eq!(s.shape_tool(), Some(tool));
    }
    // The pencil on the left leads the group: no shape.
    s.set_tool(Tool::Pencil);
    s.set_right_tool(Tool::Rect);
    assert_eq!(s.shape_tool(), None);
    // Another left tool gives the group to the right one.
    s.set_tool(Tool::Fill);
    assert_eq!(s.shape_tool(), Some(Tool::Rect));
    s.set_right_tool(Tool::Eraser);
    assert_eq!(s.shape_tool(), None);
    s.set_right_tool(Tool::Picker);
    assert_eq!(s.shape_tool(), None);
}
