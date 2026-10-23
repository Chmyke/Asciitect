//! The three variants of the Select tool (rectangle, lasso, magic wand) and how Shift and Alt
//! combine the shape they make with the selection already there.

use asciitect_core::{
    Cell, Channel, ColorId, Combine, Document, Font, GlyphId, Ink, Mask, Region, SelectShape,
    Session, Tool, flood_cells, line_cells, matching_cells,
};

const COLS: i32 = 20;
const ROWS: i32 = 10;

fn ink(glyph: u32, fg: u32) -> Cell {
    Cell {
        ink: Some(Ink {
            glyph: GlyphId(glyph),
            fg: ColorId(fg),
        }),
        bg: None,
    }
}

/// A 20 x 10 drawing with the Select tool:
/// - island one, glyph 1 in color 0, over columns 1 to 3 of rows 1 and 2;
/// - beside it, column 4 of the same rows, glyph 1 in color 1 (only the color differs);
/// - under it, columns 1 to 3 of row 3, glyph 2 in color 0 (only the glyph differs);
/// - island two, glyph 1 in color 0 again, over columns 10 and 11 of rows 5 and 6, touching
///   nothing like it.
fn session() -> Session {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    font.insert(GlyphId(2), Some('+'), vec![true]).unwrap();
    let mut doc = Document::new(COLS as u32, ROWS as u32, font).unwrap();
    let grid = doc.cel_mut(0, 0).unwrap();
    for y in 1..=2 {
        for x in 1..=3 {
            grid.set(x, y, ink(1, 0));
        }
        grid.set(4, y, ink(1, 1));
    }
    for x in 1..=3 {
        grid.set(x, 3, ink(2, 0));
    }
    for y in 5..=6 {
        for x in 10..=11 {
            grid.set(x, y, ink(1, 0));
        }
    }
    let mut s = Session::new(doc);
    s.set_tool(Tool::Select);
    s
}

fn rect(x: i32, y: i32, w: u32, h: u32) -> Region {
    Region::rect(x, y, w, h).unwrap()
}

fn cells(list: impl IntoIterator<Item = (i32, i32)>) -> Region {
    Region::from_cells(list).unwrap()
}

/// The selection drawn as rows of `#` (selected) and `.`.
fn picture(s: &Session) -> Vec<String> {
    (0..ROWS)
        .map(|y| {
            (0..COLS)
                .map(|x| {
                    if s.selection().is_some_and(|r| r.contains((x, y))) {
                        '#'
                    } else {
                        '.'
                    }
                })
                .collect()
        })
        .collect()
}

fn drag_rect(s: &mut Session, from: (i32, i32), to: (i32, i32)) {
    s.pointer_down(from.0, from.1);
    s.pointer_drag(to.0, to.1);
    s.pointer_up(to.0, to.1);
}

/// Drags the pointer through `points` in order, pressing at the first and releasing at the last.
fn lasso(s: &mut Session, points: &[(i32, i32)]) {
    let (first, rest) = points.split_first().unwrap();
    s.pointer_down(first.0, first.1);
    for p in rest {
        s.pointer_drag(p.0, p.1);
    }
    let last = points.last().unwrap();
    s.pointer_up(last.0, last.1);
}

/// A lasso around the rectangle of corners `a` and `b`, back to its start.
fn lasso_box(s: &mut Session, a: (i32, i32), b: (i32, i32)) {
    lasso(s, &[a, (b.0, a.1), b, (a.0, b.1), a]);
}

fn click(s: &mut Session, at: (i32, i32)) {
    s.pointer_down(at.0, at.1);
    s.pointer_up(at.0, at.1);
}

fn island_one() -> Region {
    rect(1, 1, 3, 2)
}

fn island_two() -> Region {
    rect(10, 5, 2, 2)
}

#[test]
fn the_rectangle_variant_is_unchanged() {
    let mut s = session();
    assert_eq!(s.select_shape(), SelectShape::Rect);
    assert_eq!(SelectShape::default(), SelectShape::Rect);
    assert_eq!(Combine::default(), Combine::Replace);
    assert_eq!(
        SelectShape::ALL,
        [SelectShape::Rect, SelectShape::Lasso, SelectShape::Wand]
    );

    drag_rect(&mut s, (7, 5), (3, 2));
    assert_eq!(s.selection(), Some(&rect(3, 2, 5, 4)));

    drag_rect(&mut s, (15, 7), (25, 12));
    assert_eq!(s.selection(), Some(&rect(15, 7, 5, 3)));

    // A press outside the drawing, released outside, selects nothing.
    drag_rect(&mut s, (-5, -5), (-1, -1));
    assert_eq!(s.selection(), None);
}

#[test]
fn a_lasso_loop_takes_its_path_and_inside() {
    let mut s = session();
    s.set_select_shape(SelectShape::Lasso);
    lasso_box(&mut s, (2, 2), (8, 6));
    assert_eq!(s.selection(), Some(&rect(2, 2, 7, 5)));

    // A triangle; the long side is closed by the straight line back to the start.
    // A press inside the selection would move it: start from none.
    s.clear_selection();
    lasso(&mut s, &[(2, 2), (8, 2), (2, 8)]);
    assert_eq!(
        picture(&s),
        [
            "....................",
            "....................",
            "..#######...........",
            "..######............",
            "..#####.............",
            "..####..............",
            "..###...............",
            "..##................",
            "..#.................",
            "....................",
        ]
    );
}

#[test]
fn a_crossing_lasso_takes_all_it_surrounds() {
    let mut s = session();
    s.set_select_shape(SelectShape::Lasso);
    // A figure of eight lying on its side: two triangles meeting at (5, 4).
    lasso(&mut s, &[(2, 2), (8, 6), (8, 2), (2, 6)]);
    let mut expected: Vec<(i32, i32)> = [
        ((2, 2), (8, 6)),
        ((8, 6), (8, 2)),
        ((8, 2), (2, 6)),
        ((2, 6), (2, 2)),
    ]
    .iter()
    .flat_map(|&(a, b)| line_cells(a, b))
    .collect();
    // The centres inside each loop.
    expected.extend([
        (3, 3),
        (3, 4),
        (3, 5),
        (4, 4),
        (6, 4),
        (7, 3),
        (7, 4),
        (7, 5),
    ]);
    assert_eq!(s.selection(), Some(&cells(expected)));

    // A loop gone round twice winds twice around its inside: still taken.
    let round = [(2, 2), (8, 2), (8, 6), (2, 6)];
    let twice: Vec<(i32, i32)> = round.iter().chain(round.iter()).copied().collect();
    s.clear_selection();
    lasso(&mut s, &[twice.as_slice(), &[(2, 2)]].concat());
    assert_eq!(s.selection(), Some(&rect(2, 2, 7, 5)));
}

#[test]
fn a_lasso_click_takes_one_cell() {
    let mut s = session();
    s.set_select_shape(SelectShape::Lasso);
    click(&mut s, (4, 3));
    assert_eq!(s.selection(), Some(&rect(4, 3, 1, 1)));
    click(&mut s, (-3, 2));
    assert_eq!(s.selection(), None);
}

#[test]
fn a_lasso_past_the_edge_is_clipped() {
    let mut s = session();
    s.set_select_shape(SelectShape::Lasso);
    lasso_box(&mut s, (-3, -3), (5, 4));
    assert_eq!(s.selection(), Some(&rect(0, 0, 6, 5)));

    lasso_box(&mut s, (15, 6), (30, 40));
    assert_eq!(s.selection(), Some(&rect(15, 6, 5, 4)));

    // Far past the pointer limit: the points are held back like any other gesture's.
    lasso_box(&mut s, (-100_000, -100_000), (100_000, 100_000));
    assert_eq!(s.selection(), Some(&rect(0, 0, 20, 10)));
}

#[test]
fn the_lasso_path_shows_while_dragging() {
    let mut s = session();
    s.set_select_shape(SelectShape::Lasso);
    drag_rect(&mut s, (0, 0), (2, 2));
    let before = s.selection().cloned();
    s.set_combine(Combine::Add);
    s.pointer_down(5, 5);
    assert_eq!(s.lasso_path(), Some(&[(5, 5)][..]));
    s.pointer_drag(8, 5);
    assert_eq!(s.lasso_path(), Some(&[(5, 5), (6, 5), (7, 5), (8, 5)][..]));
    s.pointer_drag(8, 5);
    assert_eq!(
        s.lasso_path().unwrap().len(),
        4,
        "standing still adds nothing"
    );
    // Over the path, the outline is the selection before.
    assert_eq!(s.selection_outline(), before);
    s.pointer_up(8, 5);
    assert_eq!(s.lasso_path(), None);

    s.set_select_shape(SelectShape::Rect);
    s.pointer_down(5, 5);
    assert_eq!(s.lasso_path(), None, "only a lasso has a path");
}

#[test]
fn the_wand_takes_what_fill_would_paint() {
    let mut s = session();
    s.set_select_shape(SelectShape::Wand);
    let grid = s.doc().cel(0, 0).unwrap().clone();

    // Local: the cells touching the pressed one.
    s.pointer_down(2, 1);
    assert_eq!(s.selection(), Some(&island_one()), "applied at the press");
    s.pointer_drag(15, 8);
    s.pointer_up(15, 8);
    assert_eq!(
        s.selection(),
        Some(&island_one()),
        "dragging changes nothing"
    );
    assert_eq!(
        s.selection(),
        Region::from_cells(flood_cells(&grid, (2, 1), Mask::ALL)).as_ref()
    );

    // All: every matching cell, touching or not.
    s.fill.everywhere = true;
    s.clear_selection();
    click(&mut s, (2, 1));
    let both = island_one().union(&island_two());
    assert_eq!(s.selection(), Some(&both));
    assert_eq!(
        s.selection(),
        Region::from_cells(matching_cells(&grid, ink(1, 0), Mask::ALL)).as_ref()
    );
    s.fill.everywhere = false;

    // Glyph only: the column of another color joins.
    assert!(s.toggle_channel(Channel::Color));
    assert!(s.toggle_channel(Channel::Background));
    s.clear_selection();
    click(&mut s, (2, 1));
    assert_eq!(s.selection(), Some(&rect(1, 1, 4, 2)));
    assert_eq!(
        s.selection(),
        Region::from_cells(flood_cells(&grid, (2, 1), s.mask())).as_ref()
    );

    // Color only: the row of another glyph joins instead.
    assert!(s.toggle_channel(Channel::Color));
    assert!(s.toggle_channel(Channel::Glyph));
    s.clear_selection();
    click(&mut s, (2, 1));
    assert_eq!(s.selection(), Some(&rect(1, 1, 3, 3)));
    assert_eq!(
        s.selection(),
        Region::from_cells(flood_cells(&grid, (2, 1), s.mask())).as_ref()
    );

    // An empty cell takes the empty cells around it.
    assert!(s.toggle_channel(Channel::Glyph));
    assert!(s.toggle_channel(Channel::Background));
    assert_eq!(s.mask(), Mask::ALL);
    click(&mut s, (0, 0));
    assert_eq!(s.selection().unwrap().len(), 200 - 6 - 2 - 3 - 4);
}

#[test]
fn the_wand_outside_the_picture_takes_nothing() {
    let mut s = session();
    s.select_region(rect(0, 0, 3, 3));
    s.set_select_shape(SelectShape::Wand);
    click(&mut s, (-1, 4));
    assert_eq!(s.selection(), None, "without a key, the selection goes");

    s.select_region(rect(0, 0, 3, 3));
    s.set_combine(Combine::Add);
    click(&mut s, (25, 4));
    assert_eq!(s.selection(), Some(&rect(0, 0, 3, 3)));
    s.set_combine(Combine::Remove);
    click(&mut s, (25, 4));
    assert_eq!(s.selection(), Some(&rect(0, 0, 3, 3)));
}

#[test]
fn shift_adds_and_alt_removes() {
    // Rectangle.
    let mut s = session();
    drag_rect(&mut s, (2, 2), (5, 5));
    s.set_combine(Combine::Add);
    drag_rect(&mut s, (8, 2), (10, 3));
    let added = rect(2, 2, 4, 4).union(&rect(8, 2, 3, 2));
    assert_eq!(s.selection(), Some(&added));
    s.set_combine(Combine::Remove);
    drag_rect(&mut s, (2, 2), (3, 5));
    let removed = added.minus(&rect(2, 2, 2, 4)).unwrap();
    assert_eq!(s.selection(), Some(&removed));
    drag_rect(&mut s, (0, 0), (19, 9));
    assert_eq!(
        s.selection(),
        None,
        "removing everything leaves no selection"
    );
    s.set_combine(Combine::Add);
    drag_rect(&mut s, (1, 1), (2, 2));
    assert_eq!(s.selection(), Some(&rect(1, 1, 2, 2)));

    // Lasso.
    let mut s = session();
    s.set_select_shape(SelectShape::Lasso);
    lasso_box(&mut s, (2, 2), (5, 5));
    s.set_combine(Combine::Add);
    lasso_box(&mut s, (8, 2), (10, 3));
    assert_eq!(s.selection(), Some(&added));
    s.set_combine(Combine::Remove);
    lasso_box(&mut s, (2, 2), (3, 5));
    assert_eq!(s.selection(), Some(&removed));
    lasso_box(&mut s, (-1, -1), (20, 10));
    assert_eq!(s.selection(), None);
    s.set_combine(Combine::Add);
    lasso_box(&mut s, (1, 1), (2, 2));
    assert_eq!(s.selection(), Some(&rect(1, 1, 2, 2)));

    // Wand.
    let mut s = session();
    s.set_select_shape(SelectShape::Wand);
    click(&mut s, (1, 1));
    s.set_combine(Combine::Add);
    click(&mut s, (10, 5));
    assert_eq!(s.selection(), Some(&island_one().union(&island_two())));
    s.set_combine(Combine::Remove);
    click(&mut s, (1, 2));
    assert_eq!(s.selection(), Some(&island_two()));
    click(&mut s, (11, 6));
    assert_eq!(s.selection(), None);
    s.set_combine(Combine::Add);
    click(&mut s, (4, 1));
    assert_eq!(s.selection(), Some(&rect(4, 1, 1, 2)));
}

#[test]
fn the_rectangle_outline_shows_the_combined_result() {
    let mut s = session();
    drag_rect(&mut s, (2, 2), (5, 5));
    s.set_combine(Combine::Add);
    s.pointer_down(4, 4);
    s.pointer_drag(8, 7);
    assert_eq!(
        s.selection_outline(),
        Some(rect(2, 2, 4, 4).union(&rect(4, 4, 5, 4)))
    );
    s.pointer_up(8, 7);

    let mut s = session();
    drag_rect(&mut s, (2, 2), (5, 5));
    s.set_combine(Combine::Remove);
    s.pointer_down(0, 0);
    s.pointer_drag(9, 3);
    assert_eq!(s.selection_outline(), Some(rect(2, 4, 4, 2)));
    let revision = s.selection_revision();
    s.pointer_drag(9, 9);
    assert!(s.selection_revision() > revision);
    assert_eq!(s.selection_outline(), None, "everything is taken away");
    s.pointer_up(9, 9);
    assert_eq!(s.selection(), None);
}

#[test]
fn with_shift_a_press_inside_starts_a_new_shape() {
    for combine in [Combine::Add, Combine::Remove] {
        let mut s = session();
        drag_rect(&mut s, (1, 1), (5, 5));
        let grid = s.doc().clone();
        s.set_combine(combine);
        s.pointer_down(2, 2);
        assert!(!s.has_floating_selection(), "{combine:?} does not move");
        s.pointer_drag(8, 8);
        s.pointer_up(8, 8);
        assert_eq!(s.doc(), &grid, "{combine:?} leaves the drawing alone");
        let expected = match combine {
            Combine::Add => Some(rect(1, 1, 5, 5).union(&rect(2, 2, 7, 7))),
            _ => rect(1, 1, 5, 5).minus(&rect(2, 2, 7, 7)),
        };
        assert_eq!(s.selection(), expected.as_ref());
    }
}

#[test]
fn the_combine_is_read_at_the_press() {
    let mut s = session();
    drag_rect(&mut s, (1, 1), (3, 3));
    s.pointer_down(10, 5);
    s.set_combine(Combine::Add);
    s.pointer_drag(12, 7);
    s.pointer_up(12, 7);
    assert_eq!(s.selection(), Some(&rect(10, 5, 3, 3)));

    // And the other way round.
    s.pointer_down(1, 1);
    s.set_combine(Combine::Replace);
    s.pointer_drag(2, 2);
    s.pointer_up(2, 2);
    assert_eq!(
        s.selection(),
        Some(&rect(10, 5, 3, 3).union(&rect(1, 1, 2, 2)))
    );
}

#[test]
fn escape_brings_back_the_selection_before() {
    for shape in SelectShape::ALL {
        for combine in [Combine::Replace, Combine::Add, Combine::Remove] {
            let mut s = session();
            s.select_region(rect(1, 1, 2, 2));
            s.set_select_shape(shape);
            s.set_combine(combine);
            s.pointer_down(10, 5);
            s.pointer_drag(12, 7);
            assert!(s.cancel_pointer_gesture(), "{shape:?} {combine:?}");
            assert_eq!(
                s.selection(),
                Some(&rect(1, 1, 2, 2)),
                "{shape:?} {combine:?}"
            );
            assert_eq!(s.lasso_path(), None);
            s.pointer_up(12, 7);
            assert_eq!(s.selection(), Some(&rect(1, 1, 2, 2)));
        }
    }
}

#[test]
fn changing_the_variant_cancels_a_selection_gesture() {
    let mut s = session();
    s.select_region(rect(1, 1, 2, 2));
    s.pointer_down(10, 5);
    s.pointer_drag(12, 7);
    assert_eq!(s.selection(), None);
    s.set_select_shape(SelectShape::Rect);
    assert!(s.gesture_button().is_some(), "the same variant goes on");
    s.set_select_shape(SelectShape::Lasso);
    assert_eq!(s.select_shape(), SelectShape::Lasso);
    assert_eq!(s.gesture_button(), None);
    assert_eq!(s.selection(), Some(&rect(1, 1, 2, 2)));
    s.pointer_up(12, 7);
    assert_eq!(s.selection(), Some(&rect(1, 1, 2, 2)));
    assert!(!s.can_undo(), "a variant is not an edit");
}

#[test]
fn with_shift_a_floating_paste_is_set_down_first() {
    let mut s = session();
    s.select_region(island_one());
    s.copy();
    s.paste(14, 7);
    assert!(s.has_floating_selection());
    s.set_combine(Combine::Add);
    drag_rect(&mut s, (0, 8), (1, 9));
    assert!(!s.has_floating_selection());
    assert_eq!(s.doc().cel(0, 0).unwrap().get(15, 8), Some(ink(1, 0)));
    assert_eq!(
        s.selection(),
        Some(&rect(14, 7, 3, 2).union(&rect(0, 8, 2, 2)))
    );
}

/// The largest drawing, every cell alike, with the wand chosen.
fn large_uniform() -> Session {
    let side = asciitect_core::MAX_CANVAS;
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    let mut s = Session::new(Document::new(side, side, font).unwrap());
    s.set_tool(Tool::Select);
    s.set_select_shape(SelectShape::Wand);
    s
}

#[test]
fn the_wand_on_a_large_uniform_picture_takes_the_whole_rectangle() {
    let side = asciitect_core::MAX_CANVAS;
    let mut s = large_uniform();
    click(&mut s, (500, 300));
    let whole = rect(0, 0, side, side);
    assert_eq!(s.selection(), Some(&whole));
    assert!(
        s.selection().unwrap().is_rect(),
        "a full rectangle carries no bits"
    );
    s.clear_selection();
    s.fill.everywhere = true;
    click(&mut s, (500, 300));
    assert_eq!(s.selection(), Some(&whole));
    assert!(s.selection().unwrap().is_rect());
}

#[test]
#[cfg_attr(debug_assertions, ignore = "timing only means something in release")]
fn the_wand_on_the_largest_picture_is_quick() {
    let mut s = large_uniform();
    for everywhere in [false, true] {
        s.clear_selection();
        s.fill.everywhere = everywhere;
        let start = std::time::Instant::now();
        click(&mut s, (500, 300));
        let elapsed = start.elapsed();
        eprintln!("wand on 1024 x 1024 cells, All {everywhere}: {elapsed:?}");
        assert!(s.selection().unwrap().is_rect());
        assert!(elapsed.as_secs_f64() < 0.25, "took {elapsed:?}");
    }
}
