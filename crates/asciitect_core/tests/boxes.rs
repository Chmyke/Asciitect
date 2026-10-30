//! The box: the Rectangle variant that draws its frame in box drawing characters and joins them
//! with the frame lines already on the layer.

use asciitect_core::{
    BoxStyle, Cell, Channel, ColorId, Document, Font, GlyphId, Ink, Mirror, RectShape, Rgb,
    Session, Tool,
};

/// The characters of every test font besides the frames.
const PLAIN: &str = "#A-|+ ";

/// The 40 rules and 8 blocks of code page 437, as `asciitect_io::builtin` lists them.
const PC_SET: &str = "─│┌┐└┘├┤┬┴┼═║╒╓╔╕╖╗╘╙╚╛╜╝╞╟╠╡╢╣╤╥╦╧╨╩╪╫╬▀▄█▌▐░▒▓";

fn glyph(ch: char) -> GlyphId {
    GlyphId(ch as u32)
}

/// A font of one-pixel cells with `chars`, each glyph numbered by its character.
fn font_of(chars: impl Iterator<Item = char>) -> Font {
    let mut font = Font::new(1, 1).unwrap();
    for ch in chars {
        font.insert(glyph(ch), Some(ch), vec![true]).unwrap();
    }
    font
}

/// A font with every frame and block character.
fn full_font() -> Font {
    font_of(PLAIN.chars().chain('\u{2500}'..='\u{259F}'))
}

/// A font with the box characters of the PC only.
fn pc_font() -> Font {
    font_of(PLAIN.chars().chain(PC_SET.chars()))
}

/// A `cols` by `rows` drawing in `font` with the box tool in `style` and a `#` brush.
fn boxing_in(cols: u32, rows: u32, font: Font, style: BoxStyle) -> Session {
    let mut s = Session::new(Document::new(cols, rows, font).unwrap());
    s.set_tool(Tool::Rect);
    s.set_rect_shape(RectShape::Box);
    assert!(s.set_box_style(style), "{style:?}");
    s.brush.glyph = Some(glyph('#'));
    s
}

fn boxing(cols: u32, rows: u32, style: BoxStyle) -> Session {
    boxing_in(cols, rows, full_font(), style)
}

/// A new session on the drawing of `s` with `text` laid out from the top row, `.` for an empty
/// cell, and the tool settings of `s`: nothing to undo.
fn put(s: &mut Session, text: &[&str]) {
    let mut doc = s.doc().clone();
    for (y, line) in text.iter().enumerate() {
        for (x, ch) in line.chars().enumerate() {
            let cell = Cell {
                ink: (ch != '.').then(|| Ink {
                    glyph: glyph(ch),
                    fg: ColorId(0),
                }),
                bg: None,
            };
            doc.cel_mut(0, 0).unwrap().set(x as i32, y as i32, cell);
        }
    }
    let (shape, style, filled) = (s.rect_shape(), s.box_style(), s.filled);
    *s = Session::new(doc);
    s.set_tool(Tool::Rect);
    s.set_rect_shape(shape);
    assert!(s.set_box_style(style));
    s.filled = filled;
    s.brush.glyph = Some(glyph('#'));
}

fn char_at(s: &Session, x: i32, y: i32) -> char {
    let cell = s.doc().cel(0, s.frame()).unwrap().get(x, y).unwrap();
    cell.ink.map_or('.', |ink| {
        s.doc()
            .font
            .get(ink.glyph)
            .and_then(|g| g.ch())
            .unwrap_or('?')
    })
}

/// The drawing as text, one line per row, `.` for an empty cell.
fn rows(s: &Session) -> Vec<String> {
    (0..s.doc().rows() as i32)
        .map(|y| {
            (0..s.doc().cols() as i32)
                .map(|x| char_at(s, x, y))
                .collect()
        })
        .collect()
}

fn drag(s: &mut Session, from: (i32, i32), to: (i32, i32)) {
    s.pointer_down(from.0, from.1);
    s.pointer_drag(to.0, to.1);
    s.pointer_up(to.0, to.1);
}

#[test]
fn a_box_draws_its_frame() {
    let mut s = boxing(6, 5, BoxStyle::Single);
    put(&mut s, &["......", "......", "..A..."]);
    drag(&mut s, (1, 1), (4, 3));
    assert_eq!(rows(&s), ["......", ".┌──┐.", ".│A.│.", ".└──┘.", "......"]);
    let mut s = boxing(5, 3, BoxStyle::Double);
    drag(&mut s, (4, 2), (0, 0));
    assert_eq!(rows(&s), ["╔═══╗", "║...║", "╚═══╝"]);
    let mut s = boxing(5, 3, BoxStyle::Ascii);
    drag(&mut s, (0, 0), (4, 2));
    assert_eq!(rows(&s), ["+---+", "|...|", "+---+"]);
    let mut s = boxing(5, 3, BoxStyle::Rounded);
    drag(&mut s, (0, 0), (4, 2));
    assert_eq!(rows(&s), ["╭───╮", "│...│", "╰───╯"]);
    let mut s = boxing(5, 3, BoxStyle::Heavy);
    drag(&mut s, (0, 1), (4, 1));
    assert_eq!(rows(&s), [".....", "━━━━━", "....."]);
}

#[test]
fn two_boxes_make_a_table() {
    let mut s = boxing(9, 5, BoxStyle::Single);
    drag(&mut s, (0, 0), (4, 2));
    drag(&mut s, (4, 0), (8, 2));
    drag(&mut s, (0, 2), (4, 4));
    assert_eq!(
        rows(&s),
        [
            "┌───┬───┐",
            "│...│...│",
            "├───┼───┘",
            "│...│....",
            "└───┘....",
        ]
    );
}

#[test]
fn nine_boxes_make_a_three_by_three_table() {
    let mut s = boxing(10, 10, BoxStyle::Single);
    for j in 0..3 {
        for i in 0..3 {
            drag(&mut s, (3 * i, 3 * j), (3 * i + 3, 3 * j + 3));
        }
    }
    let expected = [
        "┌──┬──┬──┐",
        "│..│..│..│",
        "│..│..│..│",
        "├──┼──┼──┤",
        "│..│..│..│",
        "│..│..│..│",
        "├──┼──┼──┤",
        "│..│..│..│",
        "│..│..│..│",
        "└──┴──┴──┘",
    ];
    assert_eq!(rows(&s), expected);
}

#[test]
fn a_box_over_another_style_joins_with_a_mixed_character_or_its_own() {
    let mut s = boxing(7, 5, BoxStyle::Double);
    drag(&mut s, (0, 0), (4, 4));
    s.set_box_style(BoxStyle::Single);
    drag(&mut s, (2, 2), (6, 4));
    // `╫` where the single top crosses the double side, `╨` where the single bottom meets the
    // double corner; along the double bottom the single box wins, and its corner there has no
    // mixed character (`┴`).
    assert_eq!(
        rows(&s),
        ["╔═══╗..", "║...║..", "║.┌─╫─┐", "║.│.║.│", "╚═┴─╨─┘"]
    );
    s.set_box_style(BoxStyle::Heavy);
    drag(&mut s, (4, 0), (6, 1));
    // Heavy over double has no mixed character: the heavy junction.
    assert_eq!(rows(&s)[0], "╔═══┳━┓");
}

#[test]
fn a_font_without_the_mixed_character_takes_the_box_style() {
    let without: String = PC_SET.chars().filter(|&ch| ch != '╫').collect();
    let mut s = boxing_in(
        7,
        5,
        font_of(PLAIN.chars().chain(without.chars())),
        BoxStyle::Double,
    );
    drag(&mut s, (0, 0), (4, 4));
    s.set_box_style(BoxStyle::Single);
    drag(&mut s, (2, 2), (6, 4));
    assert_eq!(rows(&s)[2], "║.┌─┼─┐");
}

#[test]
fn rounded_corners_are_arcs_and_its_junctions_light() {
    let mut s = boxing(7, 3, BoxStyle::Rounded);
    drag(&mut s, (0, 0), (3, 2));
    drag(&mut s, (3, 0), (6, 2));
    assert_eq!(rows(&s), ["╭──┬──╮", "│..│..│", "╰──┴──╯"]);
}

#[test]
fn ascii_crosses_into_plus_and_unicode_overwrites_a_plus() {
    let mut s = boxing(7, 5, BoxStyle::Ascii);
    drag(&mut s, (0, 0), (4, 2));
    drag(&mut s, (2, 1), (6, 4));
    assert_eq!(
        rows(&s),
        ["+---+..", "|.+-+-+", "+-+-+.|", "..|...|", "..+---+"]
    );
    let mut s = boxing(5, 3, BoxStyle::Single);
    put(&mut s, &["..+..", "..+..", "..+.."]);
    drag(&mut s, (0, 1), (4, 1));
    assert_eq!(rows(&s), ["..+..", "─────", "..+.."]);
}

#[test]
fn letters_are_overwritten() {
    let mut s = boxing(4, 3, BoxStyle::Single);
    put(&mut s, &["AAAA", "AAAA", "AAAA"]);
    drag(&mut s, (0, 0), (3, 2));
    assert_eq!(rows(&s), ["┌──┐", "│AA│", "└──┘"]);
}

#[test]
fn a_box_past_the_edge_keeps_its_sides_straight() {
    let mut s = boxing(6, 5, BoxStyle::Single);
    drag(&mut s, (-2, 1), (3, 3));
    assert_eq!(rows(&s), ["......", "───┐..", "...│..", "───┘..", "......"]);
    let shown: Vec<_> = {
        s.undo();
        s.pointer_down(-2, 1);
        s.pointer_drag(3, 3);
        s.preview_cells()
    };
    let at = |x: i32, y: i32| {
        shown
            .iter()
            .find(|&&(cell, _, _)| cell == (x, y))
            .and_then(|&(_, _, glyph)| glyph)
    };
    assert_eq!(at(0, 1), Some(glyph('─')));
    assert_eq!(at(-2, 1), Some(glyph('┌')));
}

/// What the preview shows of each cell on the canvas, as the glyph it writes.
fn previewed(s: &Session) -> Vec<((i32, i32), char)> {
    let (cols, rows) = (s.doc().cols() as i32, s.doc().rows() as i32);
    let mut cells: Vec<_> = s
        .preview_cells()
        .into_iter()
        .filter(|&((x, y), _, _)| x >= 0 && y >= 0 && x < cols && y < rows)
        .map(|((x, y), reflection, glyph)| {
            let look = s
                .painted_preview_with(Tool::Rect, x, y, reflection, glyph)
                .unwrap();
            let id = look.ink.map(|(id, _)| id).unwrap();
            let ch = s.doc().font.get(id).and_then(|g| g.ch()).unwrap();
            ((x, y), ch)
        })
        .collect();
    cells.sort_unstable();
    cells
}

#[test]
fn preview_equals_release() {
    for style in [BoxStyle::Single, BoxStyle::Double] {
        let mut s = boxing(12, 6, style);
        put(
            &mut s,
            &[
                "............",
                "..┌─┐.......",
                "..│.│.......",
                "..└─┘.......",
            ],
        );
        assert!(s.set_mirror(Mirror::OFF.with_vertical(true, 12)));
        s.filled = true;
        s.pointer_down(0, 0);
        s.pointer_drag(3, 4);
        let shown = previewed(&s);
        let cells: Vec<_> = s.preview().into_iter().map(|(cell, _)| cell).collect();
        let listed: Vec<_> = s
            .preview_cells()
            .into_iter()
            .map(|(cell, _, _)| cell)
            .collect();
        assert_eq!(cells, listed);
        s.pointer_up(3, 4);
        let written: Vec<_> = shown
            .iter()
            .map(|&((x, y), _)| ((x, y), char_at(&s, x, y)))
            .collect();
        assert_eq!(shown, written, "{style:?}");
        assert!(shown.iter().any(|&(_, ch)| ch == '#'), "{style:?} filled");
    }
}

#[test]
fn mirror_joins_on_the_state_before() {
    let a = ((2, 0), (5, 2));
    let b = ((4, 0), (7, 2));
    let mut mirrored = boxing(10, 3, BoxStyle::Single);
    assert!(mirrored.set_mirror(Mirror::OFF.with_vertical(true, 10)));
    drag(&mut mirrored, a.0, a.1);
    for (first, second) in [(a, b), (b, a)] {
        let mut s = boxing(10, 3, BoxStyle::Single);
        drag(&mut s, first.0, first.1);
        drag(&mut s, second.0, second.1);
        assert_eq!(rows(&mirrored), rows(&s));
    }
    assert_eq!(rows(&mirrored), ["..┌─┬┬─┐..", "..│.││.│..", "..└─┴┴─┘.."]);
    // The copy pressed on the other side draws the same.
    let mut other = boxing(10, 3, BoxStyle::Single);
    assert!(other.set_mirror(Mirror::OFF.with_vertical(true, 10)));
    drag(&mut other, b.1, b.0);
    assert_eq!(rows(&other), rows(&mirrored));
}

#[test]
fn a_mirrored_box_turns_its_corners() {
    let mut s = boxing(10, 3, BoxStyle::Rounded);
    assert!(s.set_mirror(Mirror::OFF.with_vertical(true, 10)));
    drag(&mut s, (0, 0), (2, 2));
    assert_eq!(rows(&s), ["╭─╮....╭─╮", "│.│....│.│", "╰─╯....╰─╯"]);
}

#[test]
fn masks() {
    let mut s = boxing(4, 3, BoxStyle::Single);
    put(&mut s, &["AAAA", "AAAA", "...."]);
    let red = s.add_color(Rgb::new(1, 2, 3));
    assert_ne!(red, ColorId(0));
    s.brush.fg = red;
    assert!(s.toggle_channel(Channel::Glyph));
    drag(&mut s, (0, 0), (3, 2));
    assert_eq!(rows(&s), ["AAAA", "AAAA", "...."]);
    let grid = s.doc().cel(0, 0).unwrap();
    for (x, y) in [(0, 0), (3, 1), (1, 0)] {
        assert_eq!(grid.get(x, y).unwrap().ink.unwrap().fg, red, "({x}, {y})");
    }
    assert_eq!(grid.get(1, 1).unwrap().ink.unwrap().fg, ColorId(0));
    // Glyph alone keeps the colors already there and draws the frame.
    let mut s = boxing(4, 3, BoxStyle::Single);
    put(&mut s, &["AAAA"]);
    let red = s.add_color(Rgb::new(1, 2, 3));
    assert_ne!(red, ColorId(0));
    s.brush.fg = red;
    assert!(s.toggle_channel(Channel::Color));
    drag(&mut s, (0, 0), (3, 2));
    assert_eq!(rows(&s), ["┌──┐", "│..│", "└──┘"]);
    let grid = s.doc().cel(0, 0).unwrap();
    assert_eq!(grid.get(1, 0).unwrap().ink.unwrap().fg, ColorId(0));
    assert_eq!(grid.get(1, 2).unwrap().ink.unwrap().fg, red);
}

#[test]
fn a_filled_box_paints_its_inside_with_the_brush() {
    let mut s = boxing(6, 4, BoxStyle::Double);
    put(&mut s, &["......", "..│..."]);
    s.filled = true;
    drag(&mut s, (0, 0), (4, 3));
    assert_eq!(rows(&s), ["╔═══╗.", "║###║.", "║###║.", "╚═══╝."]);
}

#[test]
fn shift_squares_the_box() {
    let mut s = boxing(6, 6, BoxStyle::Single);
    s.set_square_shapes(true);
    drag(&mut s, (0, 0), (4, 2));
    assert_eq!(
        rows(&s),
        ["┌───┐.", "│...│.", "│...│.", "│...│.", "└───┘.", "......"]
    );
}

#[test]
fn one_undo_step() {
    let mut s = boxing(6, 4, BoxStyle::Single);
    put(&mut s, &["..│...", "..│...", "..│..."]);
    let before = rows(&s);
    drag(&mut s, (0, 0), (5, 3));
    assert_ne!(rows(&s), before);
    s.undo();
    assert_eq!(rows(&s), before);
    assert!(!s.can_undo());
    s.redo();
    // The line keeps its arm up: the box's top crosses it.
    assert_eq!(rows(&s), ["┌─┼──┐", "│.│..│", "│.│..│", "└────┘"]);
}

#[test]
fn pc_font_greys_heavy() {
    let mut s = Session::new(Document::new(4, 4, pc_font()).unwrap());
    assert!(!s.set_box_style(BoxStyle::Heavy));
    assert_eq!(s.box_style(), BoxStyle::Single);
    let heavy = "━┃┏┓┗┛┣┫┳┻╋".chars().collect::<Vec<_>>();
    assert_eq!(s.box_offered(BoxStyle::Heavy), Err(heavy));
    assert_eq!(
        s.box_offered(BoxStyle::Rounded),
        Err(vec!['╭', '╮', '╯', '╰'])
    );
    for style in [BoxStyle::Single, BoxStyle::Double, BoxStyle::Ascii] {
        assert_eq!(s.box_offered(style), Ok(()), "{style:?}");
        assert!(s.set_box_style(style));
    }
}

#[test]
fn a_font_without_single_starts_on_ascii_or_on_the_plain_rectangle() {
    let mut s = Session::new(Document::new(4, 4, font_of(PLAIN.chars())).unwrap());
    s.set_rect_shape(RectShape::Box);
    assert_eq!(s.box_style(), BoxStyle::Ascii);
    assert_eq!(s.rect_shape(), RectShape::Box);
    let mut s = Session::new(Document::new(4, 4, font_of("#A".chars())).unwrap());
    s.set_rect_shape(RectShape::Box);
    assert_eq!(s.rect_shape(), RectShape::Plain);
    assert!(!s.boxing(Tool::Rect));
}

#[test]
fn font_change_falls_back() {
    // A PC font that is given the heavy characters, the last one as its own undo step.
    let mut s = Session::new(Document::new(6, 4, pc_font()).unwrap());
    for ch in "━┃┏┓┗┛┣┫┳┻╋".chars() {
        s.add_glyph(Some(ch)).unwrap();
    }
    s.set_tool(Tool::Rect);
    s.set_rect_shape(RectShape::Box);
    assert!(s.set_box_style(BoxStyle::Heavy));
    // Taking `╋` back loses the style: the box falls back on Single, without a word.
    s.undo();
    assert_eq!(s.box_style(), BoxStyle::Single);
    assert_eq!(s.rect_shape(), RectShape::Box);
    assert!(s.box_offered(BoxStyle::Heavy).is_err());
    // Redoing it brings the character back but not the style: no automatic return, by design.
    s.redo();
    assert!(s.box_offered(BoxStyle::Heavy).is_ok());
    assert_eq!(s.box_style(), BoxStyle::Single);
    s.brush.glyph = Some(glyph('#'));
    drag(&mut s, (0, 0), (2, 1));
    assert_eq!(rows(&s)[0], "┌─┐...");
}

#[test]
fn the_box_is_the_rectangle_of_both_buttons() {
    let mut s = boxing(6, 3, BoxStyle::Single);
    s.set_tool(Tool::Pencil);
    assert!(s.set_right_tool(Tool::Rect));
    assert!(s.boxing(Tool::Rect));
    assert!(!s.boxing(Tool::Ellipse));
    s.pointer_down_by(asciitect_core::Button::Right, 0, 0);
    s.pointer_drag(2, 2);
    s.pointer_up_by(asciitect_core::Button::Right, 2, 2);
    assert_eq!(rows(&s), ["┌─┐...", "│.│...", "└─┘..."]);
}

#[test]
fn a_box_ignores_the_thickness() {
    let mut s = boxing(5, 3, BoxStyle::Single);
    s.set_thickness(3);
    drag(&mut s, (0, 0), (4, 2));
    assert_eq!(rows(&s), ["┌───┐", "│...│", "└───┘"]);
}

#[test]
fn plain_rect_unchanged() {
    let mut s = boxing(5, 3, BoxStyle::Single);
    put(&mut s, &["..│.."]);
    s.set_rect_shape(RectShape::Plain);
    assert!(!s.boxing(Tool::Rect));
    drag(&mut s, (0, 0), (4, 2));
    assert_eq!(rows(&s), ["#####", "#...#", "#####"]);
    assert!(s.preview_cells().is_empty());
}
