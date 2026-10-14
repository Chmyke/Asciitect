//! The plain text export: characters only, one line per row.

use asciitect_core::{Cell, ColorId, Document, Font, GlyphId, Ink, Session};
use asciitect_io::{ExportError, export_text};

/// A 1 x 1 pixel font with a few characters and one invented glyph without a character.
fn font() -> (Font, GlyphId) {
    let mut font = Font::new(1, 1).unwrap();
    for ch in ['A', 'B', '?', 'é', '█'] {
        font.push(Some(ch), vec![true]).unwrap();
    }
    let invented = font.push(None, vec![true]).unwrap();
    (font, invented)
}

fn glyph(id: GlyphId) -> Cell {
    Cell {
        ink: Some(Ink {
            glyph: id,
            fg: ColorId(0),
        }),
        bg: None,
    }
}

fn ink(doc: &Document, ch: char) -> Cell {
    glyph(doc.font.by_char(ch).unwrap())
}

fn put(doc: &mut Document, layer: usize, frame: usize, x: i32, y: i32, cell: Cell) {
    doc.cel_mut(layer, frame).unwrap().set(x, y, cell).unwrap();
}

#[test]
fn a_cell_is_written_as_a_space_its_character_or_a_question_mark() {
    let (font, invented) = font();
    let mut doc = Document::new(4, 1, font).unwrap();
    let (a, b) = (ink(&doc, 'A'), ink(&doc, 'B'));
    put(&mut doc, 0, 0, 0, 0, a);
    put(&mut doc, 0, 0, 2, 0, glyph(invented));
    put(&mut doc, 0, 0, 3, 0, b);
    let export = export_text(&doc, 0).unwrap();
    assert_eq!(export.text, "A ?B\n");
    assert_eq!(export.without_character, 1);
}

#[test]
fn a_real_question_mark_is_not_counted() {
    let (font, _) = font();
    let mut doc = Document::new(2, 1, font).unwrap();
    let (a, question) = (ink(&doc, 'A'), ink(&doc, '?'));
    put(&mut doc, 0, 0, 0, 0, a);
    put(&mut doc, 0, 0, 1, 0, question);
    let export = export_text(&doc, 0).unwrap();
    assert_eq!(export.text, "A?\n");
    assert_eq!(export.without_character, 0);
}

#[test]
fn a_glyph_without_a_character_at_the_end_of_a_line_is_kept() {
    let (font, invented) = font();
    let mut doc = Document::new(3, 1, font).unwrap();
    let a = ink(&doc, 'A');
    put(&mut doc, 0, 0, 0, 0, a);
    put(&mut doc, 0, 0, 1, 0, glyph(invented));
    assert_eq!(export_text(&doc, 0).unwrap().text, "A?\n");
}

#[test]
fn a_control_character_is_written_as_a_question_mark_and_counted() {
    let (mut font, _) = font();
    let newline = font.push(Some('\n'), vec![true]).unwrap();
    let mut doc = Document::new(3, 1, font).unwrap();
    let (a, b) = (ink(&doc, 'A'), ink(&doc, 'B'));
    put(&mut doc, 0, 0, 0, 0, a);
    put(&mut doc, 0, 0, 1, 0, glyph(newline));
    put(&mut doc, 0, 0, 2, 0, b);
    let export = export_text(&doc, 0).unwrap();
    assert_eq!(export.text, "A?B\n");
    assert_eq!(export.without_character, 1);
}

#[test]
fn an_invisible_character_of_the_default_font_is_written_as_a_question_mark() {
    // The soft hyphen ships in the default font; a byte order mark in the first cell would
    // make the file start with one.
    let mut font = asciitect_io::default_font();
    assert!(font.by_char('\u{00AD}').is_some());
    font.push(
        Some('\u{FEFF}'),
        vec![false; font.cell_w() as usize * font.cell_h() as usize],
    )
    .unwrap();
    let mut doc = Document::new(3, 1, font).unwrap();
    let (mark, hyphen, a) = (ink(&doc, '\u{FEFF}'), ink(&doc, '\u{00AD}'), ink(&doc, 'A'));
    put(&mut doc, 0, 0, 0, 0, mark);
    put(&mut doc, 0, 0, 1, 0, hyphen);
    put(&mut doc, 0, 0, 2, 0, a);
    let export = export_text(&doc, 0).unwrap();
    assert_eq!(export.text, "??A\n");
    assert_eq!(export.without_character, 2);
}

#[test]
fn the_top_glyph_wins_and_a_background_hides_what_is_below() {
    let (font, _) = font();
    let mut doc = Document::new(3, 1, font).unwrap();
    let top = doc.add_layer("Top");
    let (a, b) = (ink(&doc, 'A'), ink(&doc, 'B'));
    for x in 0..3 {
        put(&mut doc, 0, 0, x, 0, a);
    }
    put(&mut doc, top, 0, 0, 0, b);
    let background = Cell {
        ink: None,
        bg: Some(ColorId(1)),
    };
    put(&mut doc, top, 0, 1, 0, background);
    assert_eq!(export_text(&doc, 0).unwrap().text, "B A\n");
}

#[test]
fn a_hidden_layer_is_not_written() {
    let (font, _) = font();
    let mut doc = Document::new(2, 1, font).unwrap();
    let top = doc.add_layer("Top");
    let (a, b) = (ink(&doc, 'A'), ink(&doc, 'B'));
    put(&mut doc, 0, 0, 1, 0, a);
    put(&mut doc, top, 0, 0, 0, b);
    doc.layer_mut(top).unwrap().visible = false;
    assert_eq!(export_text(&doc, 0).unwrap().text, " A\n");
}

#[test]
fn the_requested_frame_is_written() {
    let (font, _) = font();
    let mut doc = Document::new(1, 1, font).unwrap();
    let second = doc.add_frame(100);
    let (a, b) = (ink(&doc, 'A'), ink(&doc, 'B'));
    put(&mut doc, 0, 0, 0, 0, a);
    put(&mut doc, 0, second, 0, 0, b);
    assert_eq!(export_text(&doc, second).unwrap().text, "B\n");
    assert_eq!(export_text(&doc, 2), Err(ExportError::NoSuchFrame));
}

#[test]
fn trailing_blanks_go_and_leading_blanks_stay() {
    let (font, _) = font();
    let mut doc = Document::new(4, 5, font).unwrap();
    let (a, b) = (ink(&doc, 'A'), ink(&doc, 'B'));
    put(&mut doc, 0, 0, 1, 1, a);
    put(&mut doc, 0, 0, 0, 3, b);
    assert_eq!(export_text(&doc, 0).unwrap().text, "\n A\n\nB\n");
}

#[test]
fn only_plain_spaces_are_trimmed() {
    let (mut font, _) = font();
    font.push(Some('\u{a0}'), vec![false]).unwrap();
    let mut doc = Document::new(3, 1, font).unwrap();
    let (a, no_break) = (ink(&doc, 'A'), ink(&doc, '\u{a0}'));
    put(&mut doc, 0, 0, 0, 0, a);
    put(&mut doc, 0, 0, 1, 0, no_break);
    assert_eq!(export_text(&doc, 0).unwrap().text, "A\u{a0}\n");
}

#[test]
fn an_empty_drawing_gives_an_empty_text() {
    let (font, _) = font();
    let doc = Document::new(3, 2, font).unwrap();
    let export = export_text(&doc, 0).unwrap();
    assert_eq!(export.text, "");
    assert_eq!(export.without_character, 0);
}

#[test]
fn the_text_is_utf8_with_line_feeds_only() {
    let (font, _) = font();
    let mut doc = Document::new(2, 2, font).unwrap();
    let cells = [
        ink(&doc, 'é'),
        ink(&doc, '█'),
        ink(&doc, 'A'),
        ink(&doc, 'B'),
    ];
    for (index, cell) in cells.into_iter().enumerate() {
        put(&mut doc, 0, 0, index as i32 % 2, index as i32 / 2, cell);
    }
    let text = export_text(&doc, 0).unwrap().text;
    assert_eq!(text.as_bytes(), "é█\nAB\n".as_bytes());
    assert!(!text.contains('\r'));
    assert!(!text.starts_with('\u{feff}'));
    assert!(text.ends_with('\n') && !text.ends_with("\n\n"));
}

#[test]
fn copying_everything_gives_the_same_text_as_the_export() {
    let (font, invented) = font();
    let mut doc = Document::new(2, 2, font).unwrap();
    let cells = [
        ink(&doc, 'A'),
        glyph(invented),
        ink(&doc, '?'),
        ink(&doc, 'B'),
    ];
    for (index, cell) in cells.into_iter().enumerate() {
        put(&mut doc, 0, 0, index as i32 % 2, index as i32 / 2, cell);
    }
    let mut session = Session::new(doc.clone());
    session.select_all();
    session.copy();
    let copied = session.clipboard_text().unwrap();
    assert_eq!(copied, "A?\n?B");
    assert_eq!(export_text(&doc, 0).unwrap().text, format!("{copied}\n"));
}

#[test]
fn the_largest_canvas_exports_every_row() {
    let (font, _) = font();
    let mut doc = Document::new(1024, 1024, font).unwrap();
    let a = ink(&doc, 'A');
    put(&mut doc, 0, 0, 0, 0, a);
    put(&mut doc, 0, 0, 1023, 1023, a);
    let text = export_text(&doc, 0).unwrap().text;
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 1024);
    assert_eq!(lines[0], "A");
    assert_eq!(lines[1023].len(), 1024);
    assert!(lines[1023].ends_with('A'));
}
