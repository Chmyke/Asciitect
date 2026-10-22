//! A glyph the new font has no character for stays an ordinary glyph of the drawing.

use asciitect_core::{Document, Font, GlyphId, Session, Tool};

const HASH: GlyphId = GlyphId(1);
const E_ACUTE: GlyphId = GlyphId(2);

/// A drawing with `é` in its first cell, then a font that has `#` and `A` but no `é`.
fn session() -> Session {
    let mut font = Font::new(2, 1).unwrap();
    font.insert(HASH, Some('#'), vec![true, true]).unwrap();
    font.insert(E_ACUTE, Some('é'), vec![true, false]).unwrap();
    let mut s = Session::new(Document::new(3, 1, font).unwrap());
    s.brush.glyph = Some(E_ACUTE);
    click(&mut s, 0, 0);
    let mut other = Font::new(2, 2).unwrap();
    other.insert(GlyphId(1), Some('#'), vec![false; 4]).unwrap();
    other.insert(GlyphId(7), Some('A'), vec![true; 4]).unwrap();
    s.use_font(other).unwrap();
    assert_eq!(glyph_at(&s, 0), Some(E_ACUTE));
    s
}

fn click(s: &mut Session, x: i32, y: i32) {
    s.pointer_down(x, y);
    s.pointer_up(x, y);
}

fn glyph_at(s: &Session, x: i32) -> Option<GlyphId> {
    s.doc()
        .cel(0, 0)
        .unwrap()
        .get(x, 0)
        .unwrap()
        .ink
        .map(|ink| ink.glyph)
}

/// A drawing with `é` in its first cell and `#` in its second, before any font change.
fn drawing() -> Session {
    let mut font = Font::new(2, 1).unwrap();
    font.insert(HASH, Some('#'), vec![true, true]).unwrap();
    font.insert(E_ACUTE, Some('é'), vec![true, false]).unwrap();
    font.insert(GlyphId(3), None, vec![false, true]).unwrap();
    let mut s = Session::new(Document::new(3, 1, font).unwrap());
    for (x, glyph) in [(0, E_ACUTE), (1, HASH), (2, GlyphId(3))] {
        s.brush.glyph = Some(glyph);
        click(&mut s, x, 0);
    }
    s
}

/// A font with `#`, `e` (lit on the left, like `é`) and `-` (unlit), and no `é`.
fn without_e_acute() -> Font {
    let mut font = Font::new(2, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true, true])
        .unwrap();
    font.insert(GlyphId(20), Some('-'), vec![false, false])
        .unwrap();
    font.insert(GlyphId(21), Some('e'), vec![true, false])
        .unwrap();
    font
}

#[test]
fn a_trial_counts_the_cells_whose_character_the_font_lacks() {
    let mut s = drawing();
    assert!(s.lacking_glyphs().is_none(), "nothing is tried yet");
    s.begin_font_trial();
    s.try_font(&without_e_acute()).unwrap();
    let lacking: Vec<_> = s
        .lacking_glyphs()
        .unwrap()
        .iter()
        .map(|(&id, &n)| (id, n))
        .collect();
    assert_eq!(
        lacking,
        [(E_ACUTE, 1)],
        "a glyph without a character is never lacking"
    );
    s.cancel_font_trial();
    assert!(s.lacking_glyphs().is_none());
}

#[test]
fn without_replacement_a_kept_font_keeps_the_lacking_glyph() {
    let mut s = drawing();
    s.begin_font_trial();
    s.try_font(&without_e_acute()).unwrap();
    s.finish_font_trial().unwrap();
    assert_eq!(glyph_at(&s, 0), Some(E_ACUTE));
}

#[test]
fn replacement_shows_then_keeps_the_closest_character_in_one_undo_step() {
    let mut s = drawing();
    let before = s.doc().clone();
    s.begin_font_trial();
    s.try_font(&without_e_acute()).unwrap();
    s.set_replace_lacking(true).unwrap();
    assert!(s.replaces_lacking());
    assert_eq!(
        s.doc().font.get(E_ACUTE).unwrap().bits(),
        &[true, false],
        "the drawing shows the closest character, `e`"
    );
    assert_eq!(
        glyph_at(&s, 0),
        Some(E_ACUTE),
        "nothing is written while trying"
    );
    s.finish_font_trial().unwrap();
    assert_eq!(glyph_at(&s, 0), s.doc().font.by_char('e'));
    assert_eq!(glyph_at(&s, 1), Some(HASH));
    assert_eq!(glyph_at(&s, 2), Some(GlyphId(3)));
    s.undo();
    assert_eq!(s.doc(), &before, "font and cells come back together");
}

#[test]
fn turning_replacement_off_shows_the_glyph_again() {
    let mut s = drawing();
    s.begin_font_trial();
    s.try_font(&without_e_acute()).unwrap();
    let kept = s.doc().font.clone();
    s.set_replace_lacking(true).unwrap();
    s.set_replace_lacking(false).unwrap();
    assert_eq!(s.doc().font, kept);
}

#[test]
fn a_frame_character_is_replaced_by_the_one_with_the_same_arms() {
    // 5 × 5 cells: `╭` is a small arc down and right; the blank and `-` are closer pixel for
    // pixel than this `┌`, whose arms lie elsewhere, but only `┌` has the same arms.
    let lit = |pixels: &[(usize, usize)]| {
        let mut bits = vec![false; 25];
        for &(row, col) in pixels {
            bits[row * 5 + col] = true;
        }
        bits
    };
    let mut font = Font::new(5, 5).unwrap();
    let arc = lit(&[(2, 4), (2, 3), (3, 2), (4, 2)]);
    font.insert(GlyphId(1), Some('╭'), arc).unwrap();
    let mut s = Session::new(Document::new(1, 1, font).unwrap());
    s.brush.glyph = Some(GlyphId(1));
    click(&mut s, 0, 0);
    let mut other = Font::new(5, 5).unwrap();
    other
        .insert(GlyphId(30), Some(' '), vec![false; 25])
        .unwrap();
    let dash = lit(&[(2, 0), (2, 1), (2, 2), (2, 3), (2, 4)]);
    other.insert(GlyphId(31), Some('-'), dash).unwrap();
    let corner = lit(&[(1, 1), (1, 2), (1, 3), (1, 4), (2, 1), (3, 1), (4, 1)]);
    other.insert(GlyphId(32), Some('┌'), corner).unwrap();
    s.begin_font_trial();
    s.try_font(&other).unwrap();
    s.set_replace_lacking(true).unwrap();
    s.finish_font_trial().unwrap();
    assert_eq!(glyph_at(&s, 0), s.doc().font.by_char('┌'));
}

#[test]
fn a_glyph_with_ink_is_never_replaced_by_a_blank_one() {
    let mut font = Font::new(3, 1).unwrap();
    font.insert(GlyphId(1), Some('·'), vec![false, true, false])
        .unwrap();
    let mut s = Session::new(Document::new(1, 1, font).unwrap());
    s.brush.glyph = Some(GlyphId(1));
    click(&mut s, 0, 0);
    let mut other = Font::new(3, 1).unwrap();
    other
        .insert(GlyphId(30), Some(' '), vec![false; 3])
        .unwrap();
    other.insert(GlyphId(31), Some('#'), vec![true; 3]).unwrap();
    s.begin_font_trial();
    s.try_font(&other).unwrap();
    s.set_replace_lacking(true).unwrap();
    s.finish_font_trial().unwrap();
    assert_eq!(glyph_at(&s, 0), s.doc().font.by_char('#'));
}

#[test]
fn the_fill_repaints_a_glyph_the_new_font_lacks() {
    let mut s = session();
    s.tool = Tool::Fill;
    s.brush.glyph = s.doc().font.by_char('A');
    click(&mut s, 0, 0);
    assert_eq!(glyph_at(&s, 0), s.doc().font.by_char('A'));
}

#[test]
fn the_pencil_repaints_a_glyph_the_new_font_lacks() {
    let mut s = session();
    s.tool = Tool::Pencil;
    s.brush.glyph = s.doc().font.by_char('A');
    click(&mut s, 0, 0);
    assert_eq!(glyph_at(&s, 0), s.doc().font.by_char('A'));
}

#[test]
fn text_overwrites_a_glyph_the_new_font_lacks() {
    let mut s = session();
    s.tool = Tool::Text;
    click(&mut s, 0, 0);
    s.type_char('A');
    assert_eq!(glyph_at(&s, 0), s.doc().font.by_char('A'));
}

#[test]
fn the_fill_recolors_a_glyph_the_new_font_lacks() {
    let mut s = session();
    s.tool = Tool::Fill;
    s.brush.glyph = Some(E_ACUTE);
    let color = s.doc().palette.len() as u32 - 1;
    s.brush.fg = asciitect_core::ColorId(color);
    let before = s.doc().cel(0, 0).unwrap().get(0, 0).unwrap();
    click(&mut s, 0, 0);
    let after = s.doc().cel(0, 0).unwrap().get(0, 0).unwrap();
    assert_eq!(after.ink.unwrap().glyph, E_ACUTE);
    assert_ne!(before, after, "the cell takes the brush's color");
}
