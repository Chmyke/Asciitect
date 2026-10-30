//! Big letters in the Text tool: a click with a variant of big letters anchors them, the lines
//! the interface lays out float there as a paste would while they are typed, Cancel leaves the
//! drawing and its history as they were, and Place turns them into a paste set down in one step.

use asciitect_core::{
    Cell, ColorId, Document, Font, GlyphId, Ink, MAX_CANVAS, PasteNotice, Refused, Rgb, Session,
    TextShape, Tool, Well,
};

const SLASH: GlyphId = GlyphId(3);
const UNDERSCORE: GlyphId = GlyphId(5);
const HASH: GlyphId = GlyphId(6);
const BLOCK: GlyphId = GlyphId(7);

/// A 1 x 1 font with `/`, `_` and `#`, and the full block when `block` says so.
fn font(block: bool) -> Font {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(SLASH, Some('/'), vec![true]).unwrap();
    font.insert(UNDERSCORE, Some('_'), vec![true]).unwrap();
    font.insert(HASH, Some('#'), vec![true]).unwrap();
    if block {
        font.insert(BLOCK, Some('█'), vec![true]).unwrap();
    }
    font
}

/// An 8 x 4 session whose cell (0, 0) holds a `#`, with the Text tool in big letters.
fn session() -> Session {
    let mut doc = Document::new(8, 4, font(true)).unwrap();
    doc.cel_mut(0, 0).unwrap().set(
        0,
        0,
        Cell {
            ink: Some(Ink {
                glyph: HASH,
                fg: ColorId(0),
            }),
            bg: None,
        },
    );
    let mut s = Session::new(doc);
    s.set_tool(Tool::Text);
    s.set_text_shape(TextShape::Big);
    s
}

fn lines(rows: &[&str]) -> Vec<String> {
    rows.iter().map(|row| row.to_string()).collect()
}

/// The cell the brush paints with `glyph`: its glyph colour, no background.
fn brush_cell(s: &Session, glyph: GlyphId) -> Cell {
    Cell {
        ink: Some(Ink {
            glyph,
            fg: s.brush.fg,
        }),
        bg: None,
    }
}

fn cell_at(s: &Session, x: i32, y: i32) -> Cell {
    s.doc().cel(0, 0).unwrap().get(x, y).unwrap()
}

#[test]
fn the_text_tool_has_three_variants_and_cells_stays_the_default() {
    let s = Session::new(Document::new(4, 4, font(true)).unwrap());
    assert_eq!(s.text_shape(), TextShape::Cells);
    assert_eq!(
        TextShape::ALL,
        [TextShape::Cells, TextShape::Big, TextShape::Pixels]
    );
}

#[test]
fn a_click_in_big_letters_anchors_them_without_a_text_cursor() {
    let mut s = session();
    s.pointer_down(2, 1);
    s.pointer_up(2, 1);
    assert_eq!(s.big_text_at(), Some((2, 1)));
    assert_eq!(s.text_cursor(), None);
    assert!(!s.accepts_text(), "the keys go to the panel's field");
    // A click outside the drawing anchors nothing.
    s.cancel_big_text();
    s.pointer_down(20, 1);
    s.pointer_up(20, 1);
    assert_eq!(s.big_text_at(), None);
    // Cells keeps its text cursor.
    s.set_text_shape(TextShape::Cells);
    s.pointer_down(1, 1);
    s.pointer_up(1, 1);
    assert!(s.accepts_text());
    assert_eq!(s.big_text_at(), None);
}

#[test]
fn the_preview_floats_at_the_click_and_follows_every_change() {
    let mut s = session();
    let before = s.doc().clone();
    s.pointer_down(2, 1);
    s.pointer_up(2, 1);
    s.preview_big_text(&lines(&["/_", "_/"]));
    assert!(s.has_floating_selection());
    assert_eq!(s.tool, Tool::Text, "the tool stays while the text is typed");
    assert_eq!(s.selection_preview_at(2, 1), Some(brush_cell(&s, SLASH)));
    assert_eq!(
        s.selection_preview_at(3, 1),
        Some(brush_cell(&s, UNDERSCORE))
    );
    assert_eq!(
        s.selection_preview_at(2, 2),
        Some(brush_cell(&s, UNDERSCORE))
    );
    assert_eq!(s.doc(), &before, "nothing is written while it floats");
    let revision = s.floating_revision();
    s.preview_big_text(&lines(&["#"]));
    assert!(s.floating_revision() > revision);
    assert_eq!(s.selection_preview_at(2, 1), Some(brush_cell(&s, HASH)));
    assert_eq!(
        s.selection_preview_at(3, 1),
        None,
        "the old preview is gone"
    );
    // Nothing to draw: nothing floats, the anchor stays for the next key.
    s.preview_big_text(&lines(&["  "]));
    assert!(!s.has_floating_selection());
    assert_eq!(s.big_text_at(), Some((2, 1)));
}

#[test]
fn blank_cells_of_big_letters_leave_the_drawing_seen_through() {
    let mut s = session();
    s.pointer_down(0, 0);
    s.pointer_up(0, 0);
    // The corner of the lines stays at the click, blank rows and columns included, so that the
    // letters already there never move as others are typed.
    s.preview_big_text(&lines(&["", " /"]));
    assert_eq!(s.selection_preview_at(1, 1), Some(brush_cell(&s, SLASH)));
    assert_eq!(
        s.selection_preview_at(0, 0),
        None,
        "the drawing shows through"
    );
    s.preview_big_text(&lines(&["/ /"]));
    assert_eq!(s.selection_preview_at(1, 0), None, "a space is transparent");
    s.place_big_text();
    s.commit_floating();
    assert_eq!(cell_at(&s, 1, 0), Cell::EMPTY);
    assert_eq!(cell_at(&s, 0, 0), brush_cell(&s, SLASH));
    assert_eq!(cell_at(&s, 2, 0), brush_cell(&s, SLASH));
}

#[test]
fn cancel_leaves_the_drawing_and_its_history_exactly_as_before() {
    let mut s = session();
    // An earlier edit, to undo and redo around the preview.
    s.set_tool(Tool::Pencil);
    s.pointer_down(5, 3);
    s.pointer_up(5, 3);
    s.undo();
    s.set_tool(Tool::Text);
    let (doc, state, undo, redo) = (s.doc().clone(), s.state_id(), s.can_undo(), s.can_redo());
    s.pointer_down(1, 1);
    s.pointer_up(1, 1);
    s.preview_big_text(&lines(&["/_/"]));
    s.preview_big_text(&lines(&["/_/", "___"]));
    s.cancel_big_text();
    assert_eq!(s.doc(), &doc);
    assert_eq!(s.state_id(), state);
    assert_eq!((s.can_undo(), s.can_redo()), (undo, redo));
    assert!(!s.has_floating_selection());
    assert_eq!(s.big_text_at(), None);
    assert_eq!(s.paste_notice(), None);
    assert_eq!(s.tool, Tool::Text);
    s.redo();
    assert_ne!(
        cell_at(&s, 5, 3),
        Cell::EMPTY,
        "the redo step outlived the preview"
    );
}

#[test]
fn a_free_colour_joins_the_palette_only_when_the_letters_are_placed() {
    let mut s = session();
    s.set_free_color(Well::Glyph, Rgb::new(1, 2, 3));
    let palette = s.doc().palette.len();
    s.pointer_down(1, 1);
    s.pointer_up(1, 1);
    s.preview_big_text(&lines(&["#"]));
    s.cancel_big_text();
    assert_eq!(
        s.doc().palette.len(),
        palette,
        "a cancelled preview adds no colour"
    );
    s.pointer_down(1, 1);
    s.pointer_up(1, 1);
    s.preview_big_text(&lines(&["#"]));
    s.place_big_text();
    s.commit_floating();
    assert_eq!(s.doc().palette.len(), palette + 1);
    let fg = cell_at(&s, 1, 1).ink.unwrap().fg;
    assert_eq!(s.doc().palette.get(fg), Some(Rgb::new(1, 2, 3)));
}

#[test]
fn the_preview_shows_a_free_colour_before_it_joins_the_palette() {
    let free = Rgb::new(1, 2, 3);
    let mut s = session();
    s.set_free_color(Well::Glyph, free);
    let palette = s.doc().palette.clone();
    s.pointer_down(1, 1);
    s.pointer_up(1, 1);
    s.preview_big_text(&lines(&["#"]));
    let shown = s.selection_preview_at(1, 1).unwrap().ink.unwrap().fg;
    assert_eq!(s.selection_preview_palette().get(shown), Some(free));
    assert_eq!(s.doc().palette, palette, "the palette waits for Place");
    s.cancel_big_text();
    assert_eq!(s.doc().palette, palette);
    assert_eq!(*s.selection_preview_palette(), palette);
    s.pointer_down(1, 1);
    s.pointer_up(1, 1);
    s.preview_big_text(&lines(&["#"]));
    let shown = s.selection_preview_at(1, 1).unwrap().ink.unwrap().fg;
    s.place_big_text();
    let placed = s.selection_preview_at(1, 1).unwrap().ink.unwrap().fg;
    assert_eq!(placed, shown, "Place keeps what the preview showed");
    assert_eq!(s.doc().palette.get(placed), Some(free));
    assert_eq!(*s.selection_preview_palette(), s.doc().palette);
}

#[test]
fn place_makes_a_paste_that_moves_and_sets_down_in_one_step() {
    let mut s = session();
    let before = s.doc().clone();
    s.pointer_down(1, 1);
    s.pointer_up(1, 1);
    s.preview_big_text(&lines(&["/#"]));
    s.place_big_text();
    assert_eq!(s.tool, Tool::Select, "the letters are moved as a paste is");
    assert!(s.has_floating_selection());
    assert_eq!(s.big_text_at(), None);
    assert!(!s.can_redo());
    // Dragged one cell right, then set down.
    s.pointer_down(1, 1);
    s.pointer_drag(2, 1);
    s.pointer_up(2, 1);
    s.commit_floating();
    assert_eq!(cell_at(&s, 2, 1), brush_cell(&s, SLASH));
    assert_eq!(cell_at(&s, 3, 1), brush_cell(&s, HASH));
    assert_eq!(cell_at(&s, 1, 1), Cell::EMPTY);
    s.undo();
    assert_eq!(s.doc(), &before, "one undo step");
    assert!(!s.can_undo());
}

#[test]
fn letters_past_the_largest_drawing_are_cut_and_said_to_be() {
    let mut s = session();
    s.pointer_down(0, 0);
    s.pointer_up(0, 0);
    let long = "#".repeat(MAX_CANVAS as usize + 50);
    s.preview_big_text(std::slice::from_ref(&long));
    assert_eq!(
        s.paste_notice(),
        Some(PasteNotice::Lost {
            missing: 0,
            cut: true
        })
    );
    let tall = vec!["#".to_string(); MAX_CANVAS as usize + 3];
    s.preview_big_text(&tall);
    assert_eq!(
        s.paste_notice(),
        Some(PasteNotice::Lost {
            missing: 0,
            cut: true
        })
    );
    // A character the drawing's font lacks is said too, as for a pasted text.
    s.preview_big_text(&lines(&["#@#"]));
    assert_eq!(
        s.paste_notice(),
        Some(PasteNotice::Lost {
            missing: 1,
            cut: false
        })
    );
    s.preview_big_text(&lines(&["##"]));
    assert_eq!(s.paste_notice(), None, "the notice follows the preview");
    s.cancel_big_text();
    assert_eq!(s.paste_notice(), None);
}

#[test]
fn a_locked_layer_refuses_the_click() {
    let mut doc = Document::new(4, 4, font(true)).unwrap();
    doc.layer_mut(0).unwrap().locked = true;
    let mut s = Session::new(doc);
    s.set_tool(Tool::Text);
    s.set_text_shape(TextShape::Pixels);
    s.pointer_down(1, 1);
    s.pointer_up(1, 1);
    assert_eq!(s.big_text_at(), None);
    assert_eq!(s.refused(), Some(Refused::LayerLocked));
}

#[test]
fn another_tool_or_variant_drops_the_preview() {
    let mut s = session();
    let before = s.doc().clone();
    s.pointer_down(1, 1);
    s.pointer_up(1, 1);
    s.preview_big_text(&lines(&["#"]));
    s.set_text_shape(TextShape::Pixels);
    assert!(!s.has_floating_selection());
    assert_eq!(s.big_text_at(), None);
    s.pointer_down(1, 1);
    s.pointer_up(1, 1);
    s.preview_big_text(&lines(&["#"]));
    s.set_tool(Tool::Pencil);
    assert!(!s.has_floating_selection());
    assert_eq!(s.big_text_at(), None);
    assert_eq!(s.doc(), &before);
}

#[test]
fn big_pixels_light_the_full_block_when_the_font_has_it_else_the_hash() {
    let s = session();
    assert_eq!(s.pixel_ink(), '█');
    assert_eq!(s.big_pixel_lines("/_"), lines(&["██"]));
    let mut plain = Session::new(Document::new(4, 4, font(false)).unwrap());
    assert_eq!(plain.pixel_ink(), '#');
    assert_eq!(plain.big_pixel_lines("/"), lines(&["#"]));
    // A character chosen is kept, but only drawn while the font has it.
    plain.set_pixel_ink(Some('_'));
    assert_eq!(plain.pixel_ink(), '_');
    assert_eq!(plain.big_pixel_lines("//"), lines(&["__"]));
    plain.set_pixel_ink(Some('█'));
    assert_eq!(plain.pixel_ink(), '#');
    assert_eq!(plain.chosen_pixel_ink(), Some('█'));
    plain.set_pixel_ink(None);
    assert_eq!(plain.chosen_pixel_ink(), None);
}

#[test]
fn the_variant_and_the_pixel_character_follow_to_the_next_drawing() {
    let mut s = session();
    s.set_text_shape(TextShape::Pixels);
    s.set_pixel_ink(Some('#'));
    let mut next = Session::new(Document::new(4, 4, font(true)).unwrap());
    next.adopt_tool_settings(s.tool_settings());
    assert_eq!(next.text_shape(), TextShape::Pixels);
    assert_eq!(next.chosen_pixel_ink(), Some('#'));
}
