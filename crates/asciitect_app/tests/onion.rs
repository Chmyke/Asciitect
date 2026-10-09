use asciitect_app::animation::onion_image;
use asciitect_core::{Cell, ColorId, Document, Font, GlyphId, Ink};

#[test]
fn ghosts_only_show_changed_neighbor_pixels_without_touching_the_document() {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    let mut doc = Document::new(3, 1, font).unwrap();
    doc.add_frame(100);
    doc.add_frame(100);
    let cell = Cell {
        ink: Some(Ink {
            glyph: GlyphId(1),
            fg: ColorId(1),
        }),
        bg: None,
    };
    for f in 0..3 {
        doc.cel_mut(0, f).unwrap().set(1, 0, cell);
    }
    doc.cel_mut(0, 0).unwrap().set(0, 0, cell);
    doc.cel_mut(0, 2).unwrap().set(2, 0, cell);
    let before = doc.clone();
    let ghost = onion_image(&doc, 1).unwrap();
    assert_eq!(ghost.rgba[7], 0);
    assert!(ghost.rgba[3] > 0);
    assert!(ghost.rgba[11] > 0);
    assert_eq!(doc, before);
}
