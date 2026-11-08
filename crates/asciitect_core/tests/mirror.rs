//! The state of the mirror axes: where they are and whether they fit a canvas.

use asciitect_core::Mirror;

#[test]
fn turning_an_axis_on_puts_it_in_the_middle() {
    assert_eq!(Mirror::OFF.with_vertical(true, 80).vertical, Some(80));
    assert_eq!(Mirror::OFF.with_horizontal(true, 25).horizontal, Some(25));
    let both = Mirror::OFF
        .with_vertical(true, 80)
        .with_horizontal(true, 25);
    assert_eq!(both.with_vertical(false, 80).vertical, None);
    assert_eq!(both.with_vertical(false, 80).horizontal, Some(25));
    assert!(both.is_on());
    assert!(!Mirror::OFF.is_on());
}

#[test]
fn fits_keeps_axes_inside() {
    let axis = |v: u32| Mirror {
        vertical: Some(v),
        horizontal: None,
    };
    assert!(axis(1).fits(10, 5));
    assert!(axis(19).fits(10, 5));
    assert!(!axis(0).fits(10, 5));
    assert!(!axis(20).fits(10, 5));
    let across = Mirror {
        vertical: None,
        horizontal: Some(9),
    };
    assert!(across.fits(10, 5));
    assert!(
        !Mirror {
            horizontal: Some(10),
            ..across
        }
        .fits(10, 5)
    );
    assert!(axis(1).fits(1, 1));
    assert!(!axis(2).fits(1, 1));
    assert!(Mirror::OFF.fits(1, 1));
}

#[test]
fn a_one_cell_canvas_centers_at_one() {
    let both = Mirror {
        vertical: Some(7),
        horizontal: Some(3),
    };
    let centered = both.centered(1, 1);
    assert_eq!((centered.vertical, centered.horizontal), (Some(1), Some(1)));
    assert!(centered.fits(1, 1));
    assert_eq!(Mirror::OFF.centered(5, 5), Mirror::OFF);
}

// --- The copies of a gesture and the shared-cell rule. ---

use std::collections::{BTreeMap, BTreeSet};

use asciitect_core::{
    Cell, ColorId, Document, FillMode, Font, GlyphId, Ink, Layer, Reflection, Session, Tool, Turn,
    line_cells, mirrored_writes,
};

fn vertical(place: u32) -> Mirror {
    Mirror {
        vertical: Some(place),
        horizontal: None,
    }
}

fn horizontal(place: u32) -> Mirror {
    Mirror {
        vertical: None,
        horizontal: Some(place),
    }
}

fn both(columns: u32, rows: u32) -> Mirror {
    Mirror {
        vertical: Some(columns),
        horizontal: Some(rows),
    }
}

#[test]
fn reflect_maps_columns_around_the_axis() {
    use Reflection::*;
    assert_eq!(vertical(10).reflect(LeftRight, (0, 3)), (9, 3));
    assert_eq!(vertical(10).reflect(LeftRight, (4, 3)), (5, 3));
    assert_eq!(vertical(9).reflect(LeftRight, (4, 3)), (4, 3));
    assert_eq!(vertical(9).reflect(LeftRight, (0, 3)), (8, 3));
    assert_eq!(horizontal(10).reflect(TopBottom, (3, 0)), (3, 9));
    assert_eq!(horizontal(10).reflect(TopBottom, (3, 4)), (3, 5));
    assert_eq!(horizontal(9).reflect(TopBottom, (3, 4)), (3, 4));
    assert_eq!(horizontal(9).reflect(TopBottom, (3, 0)), (3, 8));
    assert_eq!(both(10, 9).reflect(Both, (0, 0)), (9, 8));
    assert_eq!(both(10, 9).reflect(Itself, (2, 1)), (2, 1));
    assert_eq!(Mirror::OFF.reflections(), vec![Itself]);
    assert_eq!(vertical(4).reflections(), vec![Itself, LeftRight]);
    assert_eq!(horizontal(4).reflections(), vec![Itself, TopBottom]);
    assert_eq!(
        both(4, 4).reflections(),
        vec![Itself, LeftRight, TopBottom, Both]
    );
}

#[test]
fn each_copy_turns_the_brush_by_its_flips() {
    assert!(Reflection::Itself.turns().is_empty());
    assert_eq!(Reflection::LeftRight.turns(), &[Turn::FlipHorizontal]);
    assert_eq!(Reflection::TopBottom.turns(), &[Turn::FlipVertical]);
    assert_eq!(
        Reflection::Both.turns(),
        &[Turn::FlipHorizontal, Turn::FlipVertical]
    );
}

#[test]
fn owner_follows_the_side_of_the_press() {
    use Reflection::*;
    let even = vertical(10);
    assert_eq!(even.owner((2, 0), (7, 0)), LeftRight);
    assert_eq!(even.owner((2, 0), (3, 0)), Itself);
    assert_eq!(even.owner((7, 0), (7, 0)), Itself);
    assert_eq!(even.owner((7, 0), (2, 0)), LeftRight);
    // A press on the axis counts on the left; a cell on the axis belongs to the press's side.
    let odd = vertical(9);
    assert_eq!(odd.owner((4, 0), (6, 0)), LeftRight);
    assert_eq!(odd.owner((4, 0), (1, 0)), Itself);
    assert_eq!(odd.owner((7, 0), (4, 5)), Itself);
    assert_eq!(odd.owner((1, 0), (4, 2)), Itself);
    // Two axes make four quarters.
    let quarters = both(10, 8);
    assert_eq!(quarters.owner((1, 1), (2, 2)), Itself);
    assert_eq!(quarters.owner((1, 1), (8, 1)), LeftRight);
    assert_eq!(quarters.owner((1, 1), (1, 6)), TopBottom);
    assert_eq!(quarters.owner((1, 1), (8, 6)), Both);
    // A press on the crossing counts in the top-left quarter.
    let crossing = both(9, 9);
    assert_eq!(crossing.owner((4, 4), (2, 2)), Itself);
    assert_eq!(crossing.owner((4, 4), (6, 2)), LeftRight);
    assert_eq!(crossing.owner((4, 4), (2, 6)), TopBottom);
    assert_eq!(crossing.owner((4, 4), (6, 6)), Both);
}

/// The copies of `cells` under `mirror`, `Itself` first.
fn copies_of(mirror: Mirror, cells: &[(i32, i32)]) -> Vec<(Reflection, Vec<(i32, i32)>)> {
    mirror
        .reflections()
        .into_iter()
        .map(|r| (r, cells.iter().map(|&c| mirror.reflect(r, c)).collect()))
        .collect()
}

#[test]
fn a_line_across_the_axis_stays_symmetric() {
    use Reflection::*;
    let mirror = vertical(12);
    let line = line_cells((2, 0), (10, 0));
    let writes: BTreeMap<_, _> = mirrored_writes(
        mirror,
        (2, 0),
        &copies_of(mirror, &line),
        &mut BTreeSet::new(),
    )
    .into_iter()
    .collect();
    let expected: BTreeMap<_, _> = (2..=5)
        .map(|x| ((x, 0), Itself))
        .chain((6..=9).map(|x| ((x, 0), LeftRight)))
        .chain([((10, 0), Itself), ((1, 0), LeftRight)])
        .collect();
    assert_eq!(writes, expected);
}

#[test]
fn a_reflection_never_overwrites_what_its_owner_drew_in_the_stroke() {
    use Reflection::*;
    let mirror = vertical(10);
    let mut owned = BTreeSet::new();
    let first = mirrored_writes(
        mirror,
        (2, 0),
        &[(Itself, vec![(2, 0)]), (LeftRight, vec![(7, 0)])],
        &mut owned,
    );
    assert_eq!(first, vec![((2, 0), Itself), ((7, 0), LeftRight)]);
    // The stroke passes over the reflection: neither side is overwritten by the other copy.
    let second = mirrored_writes(
        mirror,
        (2, 0),
        &[
            (Itself, vec![(7, 0), (8, 0)]),
            (LeftRight, vec![(2, 0), (1, 0)]),
        ],
        &mut owned,
    );
    assert_eq!(second, vec![((8, 0), Itself), ((1, 0), LeftRight)]);
    // The owner itself always writes again.
    let third = mirrored_writes(
        mirror,
        (2, 0),
        &[(Itself, vec![(2, 0)]), (LeftRight, vec![(7, 0)])],
        &mut owned,
    );
    assert_eq!(third, vec![((2, 0), Itself), ((7, 0), LeftRight)]);
}

#[test]
fn without_axes_the_gesture_writes_its_cells_once_in_order() {
    let cells = vec![(3, 1), (0, 0), (3, 1), (-4, 9)];
    let writes = mirrored_writes(
        Mirror::OFF,
        (3, 1),
        &[(Reflection::Itself, cells)],
        &mut BTreeSet::new(),
    );
    assert_eq!(
        writes,
        vec![
            ((3, 1), Reflection::Itself),
            ((0, 0), Reflection::Itself),
            ((-4, 9), Reflection::Itself)
        ]
    );
}

#[test]
fn with_two_axes_a_cell_its_owner_misses_stays_symmetric() {
    use Reflection::*;
    // Top-left cell (1, 1) is written by the left-right and top-bottom copies, not by the
    // gesture: its counterparts get the matching copies, so the drawing stays symmetric.
    let mirror = both(10, 10);
    let writes: BTreeMap<_, _> = mirrored_writes(
        mirror,
        (0, 0),
        &[
            (Itself, vec![(8, 1), (1, 8)]),
            (LeftRight, vec![(1, 1), (8, 8)]),
            (TopBottom, vec![(8, 8), (1, 1)]),
            (Both, vec![(1, 8), (8, 1)]),
        ],
        &mut BTreeSet::new(),
    )
    .into_iter()
    .collect();
    assert_eq!(writes[&(1, 1)], LeftRight);
    assert_eq!(writes[&(8, 1)], Itself);
    assert_eq!(writes[&(1, 8)], Both);
    assert_eq!(writes[&(8, 8)], TopBottom);
}

// --- Drawing tools write their reflections. ---

/// The characters of the test font: pairs that turn, and some that do not.
const CHARS: &str = "/\\()[]<>{}#A";

/// A glyph without a character.
const NAMELESS: GlyphId = GlyphId(500);

fn glyph(ch: char) -> GlyphId {
    GlyphId(ch as u32)
}

/// A `cols` by `rows` drawing with `mirror`, the pencil and a `/` brush.
fn drawing(cols: u32, rows: u32, mirror: Mirror) -> Session {
    let mut font = Font::new(1, 1).unwrap();
    for ch in CHARS.chars() {
        font.insert(glyph(ch), Some(ch), vec![true]).unwrap();
    }
    font.insert(NAMELESS, None, vec![true]).unwrap();
    let mut s = Session::new(Document::new(cols, rows, font).unwrap());
    assert!(mirror == Mirror::OFF || s.set_mirror(mirror));
    s.set_tool(Tool::Pencil);
    s.brush.glyph = Some(glyph('/'));
    s
}

/// The glyph at (`x`, `y`) of the first layer and the current frame, as its character.
fn char_at(s: &Session, x: i32, y: i32) -> Option<char> {
    let cell = s.doc().cel(0, s.frame()).unwrap().get(x, y).unwrap();
    cell.ink.map(|ink| {
        s.doc()
            .font
            .get(ink.glyph)
            .and_then(|g| g.ch())
            .unwrap_or('?')
    })
}

/// Row `y` as text, `.` for an empty cell.
fn row(s: &Session, y: i32) -> String {
    (0..s.doc().cols() as i32)
        .map(|x| char_at(s, x, y).unwrap_or('.'))
        .collect()
}

/// A new session on the drawing of `s` with `text` on row `y` of frame `frame`, `.` for an empty
/// cell; the tool, brush and mirror stay.
fn put(s: &mut Session, frame: usize, y: i32, text: &str) {
    let fg = s.brush.fg;
    let mut doc = s.doc().clone();
    for (x, ch) in text.chars().enumerate() {
        let cell = Cell {
            ink: (ch != '.').then(|| Ink {
                glyph: glyph(ch),
                fg,
            }),
            bg: None,
        };
        doc.cel_mut(0, frame).unwrap().set(x as i32, y, cell);
    }
    let (tool, brush, mirror) = (s.tool, s.brush, s.mirror());
    *s = Session::new(doc);
    s.set_tool(tool);
    s.brush = brush;
    assert_eq!(s.mirror(), mirror);
}

fn click(s: &mut Session, x: i32, y: i32) {
    s.pointer_down(x, y);
    s.pointer_up(x, y);
}

#[test]
fn a_mirrored_pencil_writes_turned_glyphs() {
    let mut s = drawing(10, 1, vertical(10));
    click(&mut s, 2, 0);
    assert_eq!(row(&s, 0), r"../....\..");
    s.undo();
    assert_eq!(row(&s, 0), "..........");
}

#[test]
fn a_pencil_going_back_and_forth_across_the_axis_keeps_each_side() {
    let mut s = drawing(10, 1, vertical(10));
    s.pointer_down(4, 0);
    s.pointer_drag(6, 0);
    assert_eq!(row(&s, 0), r"...\/\/...");
    // Back over the reflection: the gesture's `/` and its reflection's `\` both stay.
    s.pointer_drag(5, 0);
    s.pointer_up(5, 0);
    assert_eq!(row(&s, 0), r"...\/\/...");
}

#[test]
fn the_hover_during_a_stroke_shows_what_the_stroke_writes() {
    let mut s = drawing(10, 1, vertical(10));
    s.pointer_down(4, 0);
    s.pointer_drag(6, 0);
    // Back over cells the stroke already owns: it writes nothing there, so nothing shows.
    assert_eq!(s.hover_copies((5, 0)), vec![]);
    s.pointer_drag(5, 0);
    assert_eq!(row(&s, 0), r"...\/\/...");
    // A cell the stroke has not reached shows with the copy that writes it.
    let ahead: BTreeMap<_, _> = s.hover_copies((8, 0)).into_iter().collect();
    s.pointer_drag(8, 0);
    s.pointer_up(8, 0);
    let written = |x: i32| {
        s.doc()
            .cel(0, 0)
            .unwrap()
            .get(x, 0)
            .unwrap()
            .ink
            .map(|i| i.glyph)
    };
    for (&(x, _), &reflection) in &ahead {
        let expected = match reflection {
            Reflection::Itself => glyph('/'),
            _ => glyph('\\'),
        };
        assert_eq!(written(x), Some(expected), "cell {x} as {reflection:?}");
    }
    assert_eq!(ahead.len(), 2, "{ahead:?}");
    // Outside a stroke, the hovered cell is the press.
    let idle: BTreeMap<_, _> = s.hover_copies((5, 0)).into_iter().collect();
    assert_eq!(idle[&(5, 0)], Reflection::Itself);
}

#[test]
fn four_reflections_with_both_axes() {
    let mut s = drawing(6, 4, both(6, 4));
    click(&mut s, 0, 0);
    assert_eq!(row(&s, 0), r"/....\");
    assert_eq!(row(&s, 1), "......");
    assert_eq!(row(&s, 3), r"\..../");
    s.brush.glyph = Some(glyph('('));
    click(&mut s, 1, 1);
    assert_eq!(row(&s, 1), ".(..).");
    assert_eq!(row(&s, 2), ".(..).");
}

#[test]
fn letters_and_glyphs_without_mirror_stay() {
    let mut s = drawing(10, 1, vertical(10));
    for (x, brush) in [(0, glyph('A')), (1, glyph('#')), (2, NAMELESS)] {
        s.brush.glyph = Some(brush);
        click(&mut s, x, 0);
        let mirrored = s.doc().cel(0, 0).unwrap().get(9 - x, 0).unwrap();
        assert_eq!(mirrored.ink.map(|ink| ink.glyph), Some(brush));
    }
}

#[test]
fn a_mirror_off_writes_one_copy() {
    let mut s = drawing(10, 1, Mirror::OFF);
    click(&mut s, 2, 0);
    assert_eq!(row(&s, 0), "../.......");
}

#[test]
fn mirrored_shapes_write_turned_glyphs_and_preview_them() {
    let mut s = drawing(10, 3, vertical(10));
    s.set_tool(Tool::Rect);
    s.pointer_down(1, 0);
    s.pointer_drag(3, 2);
    let preview: BTreeMap<_, _> = s.preview().into_iter().collect();
    assert_eq!(preview[&(1, 0)], Reflection::Itself);
    assert_eq!(preview[&(8, 0)], Reflection::LeftRight);
    assert_eq!(preview.len(), 16);
    s.pointer_up(3, 2);
    assert_eq!(row(&s, 0), r".///..\\\.");
    assert_eq!(row(&s, 1), r"././..\.\.");
    assert_eq!(row(&s, 2), r".///..\\\.");
}

#[test]
fn a_mirrored_fill_everywhere_turns_the_counterpart() {
    let mut s = drawing(10, 1, vertical(10));
    put(&mut s, 0, 0, ".(.(..).).");
    s.set_tool(Tool::Fill);
    s.fill = FillMode {
        everywhere: true,
        all_frames: false,
    };
    s.brush.glyph = Some(glyph('['));
    click(&mut s, 1, 0);
    assert_eq!(row(&s, 0), ".[.[..].].");
}

#[test]
fn a_mirrored_fill_everywhere_reaches_all_frames() {
    let mut s = drawing(10, 1, vertical(10));
    let mut doc = s.doc().clone();
    doc.add_frame(100);
    let brush = s.brush;
    s = Session::new(doc);
    s.brush = brush;
    put(&mut s, 0, 0, ".(......).");
    put(&mut s, 1, 0, "...(..)...");
    s.set_tool(Tool::Fill);
    s.fill = FillMode {
        everywhere: true,
        all_frames: true,
    };
    s.brush.glyph = Some(glyph('['));
    click(&mut s, 1, 0);
    assert_eq!(row(&s, 0), ".[......].");
    s.set_frame(1);
    assert_eq!(row(&s, 0), "...[..]...");
    s.undo();
    s.set_frame(0);
    assert_eq!(row(&s, 0), ".(......).");
    s.set_frame(1);
    assert_eq!(row(&s, 0), "...(..)...");
}

#[test]
fn a_mirrored_fill_acts_when_only_a_reflection_changes() {
    let mut s = drawing(10, 1, vertical(10));
    put(&mut s, 0, 0, ".[......(.");
    s.set_tool(Tool::Fill);
    s.brush.glyph = Some(glyph('['));
    click(&mut s, 1, 0);
    assert_eq!(row(&s, 0), ".[......].");
    assert!(s.can_undo());
}

#[test]
fn a_fill_whose_reflection_is_off_the_canvas_fills_only_its_own_region() {
    // The axis lies between columns 1 and 2: the reflection of column 8 is column -5, which is
    // skipped rather than clamped onto the canvas.
    let mut s = drawing(10, 1, vertical(4));
    s.set_tool(Tool::Fill);
    click(&mut s, 8, 0);
    assert_eq!(
        char_at(&s, 0, 0),
        Some('/'),
        "no clamped reflection in column 0"
    );
    assert_eq!(row(&s, 0), "//////////");
}

#[test]
fn a_fill_pressed_off_the_canvas_does_nothing() {
    // The axis lies in the middle of column 0: column -1 reflects onto column 1.
    let mut s = drawing(10, 1, vertical(1));
    s.set_tool(Tool::Fill);
    let before = s.revision();
    click(&mut s, -1, 0);
    assert_eq!(row(&s, 0), "..........");
    assert_eq!(s.revision(), before);
    // The only step is turning the axis on.
    s.undo();
    assert_eq!(s.mirror(), Mirror::OFF);
    assert!(!s.can_undo());
}

#[test]
fn nothing_on_a_locked_layer() {
    let mut s = drawing(10, 3, vertical(10));
    s.update_layer(Layer {
        name: "locked".to_owned(),
        visible: true,
        locked: true,
        group: None,
        depth: 0,
        motion: Box::default(),
    });
    let before = s.revision();
    for tool in [
        Tool::Pencil,
        Tool::Eraser,
        Tool::Rect,
        Tool::Ellipse,
        Tool::Fill,
    ] {
        s.set_tool(tool);
        s.pointer_down(1, 0);
        s.pointer_drag(3, 2);
        s.pointer_up(3, 2);
    }
    assert_eq!(s.revision(), before);
    assert_eq!(row(&s, 0), "..........");
}

#[test]
fn the_picker_and_text_ignore_the_mirror() {
    let mut s = drawing(10, 1, vertical(10));
    put(&mut s, 0, 0, ".(......).");
    s.set_tool(Tool::Picker);
    click(&mut s, 8, 0);
    assert_eq!(s.brush.glyph, Some(glyph(')')));
    assert_eq!(row(&s, 0), ".(......).");
    assert!(!s.can_undo());
    s.set_tool(Tool::Text);
    click(&mut s, 3, 0);
    s.type_char('/');
    assert_eq!(row(&s, 0), ".(./....).");
}

#[test]
fn the_hovered_cell_shows_with_its_reflections() {
    let s = drawing(6, 4, both(6, 4));
    let hover: BTreeMap<_, _> = s.hover_copies((0, 1)).into_iter().collect();
    let expected: BTreeMap<_, _> = [
        ((0, 1), Reflection::Itself),
        ((5, 1), Reflection::LeftRight),
        ((0, 2), Reflection::TopBottom),
        ((5, 2), Reflection::Both),
    ]
    .into_iter()
    .collect();
    assert_eq!(hover, expected);
    let off = drawing(6, 4, Mirror::OFF);
    assert_eq!(off.hover_copies((2, 3)), vec![((2, 3), Reflection::Itself)]);
}

#[test]
fn a_filled_shape_dragged_far_off_the_canvas_previews_only_cells_that_can_land() {
    for tool in [Tool::Ellipse, Tool::Rect] {
        let mut s = drawing(10, 8, Mirror::OFF);
        s.set_tool(tool);
        s.filled = true;
        s.pointer_down(0, 0);
        s.pointer_drag(4000, 4000);
        let preview = s.preview();
        assert!(preview.len() <= 80, "{tool:?}: {}", preview.len());
        assert!(
            preview
                .iter()
                .all(|&((x, y), _)| (0..10).contains(&x) && (0..8).contains(&y))
        );
        // Mirrored, a cell off the canvas can reflect onto it: those stay.
        let mut s = drawing(10, 8, both(19, 15));
        s.set_tool(tool);
        s.filled = true;
        s.pointer_down(-4000, -4000);
        s.pointer_drag(4000, 4000);
        let preview = s.preview();
        assert!(preview.len() <= 19 * 15, "{tool:?}: {}", preview.len());
        s.pointer_up(4000, 4000);
        if tool == Tool::Rect {
            assert!(!row(&s, 0).contains('.'));
        }
    }
}

#[test]
fn the_colors_of_a_reflection_are_the_brush_colors() {
    let mut s = drawing(10, 1, vertical(10));
    s.brush.fg = ColorId(3);
    s.brush.bg = Some(ColorId(4));
    click(&mut s, 2, 0);
    let mirrored = s.doc().cel(0, 0).unwrap().get(7, 0).unwrap();
    assert_eq!(mirrored.ink.map(|ink| ink.fg), Some(ColorId(3)));
    assert_eq!(mirrored.bg, Some(ColorId(4)));
}
