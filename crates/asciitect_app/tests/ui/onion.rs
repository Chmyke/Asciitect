use asciitect_app::animation::{OnionSpan, onion_image};
use asciitect_core::{Cell, CellShape, ColorId, Document, Font, GlyphId, Ink};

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
    let ghost = onion_image(&doc, 1, CellShape::Native, 1, OnionSpan::default()).unwrap();
    assert_eq!(ghost.rgba[7], 0);
    assert!(ghost.rgba[3] > 0);
    assert!(ghost.rgba[11] > 0);
    assert_eq!(doc, before);
}

#[test]
fn an_onion_region_is_the_same_pixels_as_that_part_of_the_whole_overlay() {
    use asciitect_app::animation::onion_region;
    use asciitect_core::CellRect;
    let mut font = Font::new(2, 3).unwrap();
    font.insert(
        GlyphId(1),
        Some('#'),
        vec![true, false, false, true, true, false],
    )
    .unwrap();
    let mut doc = Document::new(5, 4, font).unwrap();
    doc.add_frame(100);
    doc.add_frame(100);
    let mut n = 7u32;
    for f in 0..3 {
        for y in 0..4 {
            for x in 0..5 {
                n = n.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                let ink = (n >> 16).is_multiple_of(3);
                let cell = Cell {
                    ink: ink.then_some(Ink {
                        glyph: GlyphId(1),
                        fg: ColorId((n >> 20) % 4),
                    }),
                    bg: (n >> 24).is_multiple_of(4).then_some(ColorId(2)),
                };
                doc.cel_mut(0, f).unwrap().set(x, y, cell);
            }
        }
    }
    for frame in 0..3 {
        let whole = onion_image(&doc, frame, CellShape::Native, 1, OnionSpan::default()).unwrap();
        let rect = CellRect {
            x: 1,
            y: 2,
            w: 3,
            h: 2,
        };
        let (_, _, part) = onion_region(
            &doc,
            frame,
            rect,
            CellShape::Native,
            1,
            OnionSpan::default(),
        )
        .unwrap();
        assert_eq!((part.width, part.height), (6, 6));
        for row in 0..6usize {
            let from = ((6 + row) * whole.width as usize + 2) * 4;
            assert_eq!(
                &part.rgba[row * 24..(row + 1) * 24],
                &whole.rgba[from..from + 24],
                "frame {frame}, row {row}"
            );
        }
    }
}

#[test]
fn the_span_shows_farther_frames_fainter_and_the_nearest_wins() {
    // Five frames of a row of five cells of one pixel: frame `f` draws cell `f` alone, so
    // pixel `x` of the overlay tells how far frame `x` is from the current one.
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    let mut doc = Document::new(5, 1, font).unwrap();
    for _ in 1..5 {
        doc.add_frame(100);
    }
    let cell = Cell {
        ink: Some(Ink {
            glyph: GlyphId(1),
            fg: ColorId(1),
        }),
        bg: None,
    };
    for f in 0..5 {
        doc.cel_mut(0, f).unwrap().set(f as i32, 0, cell);
    }
    let ghost = onion_image(
        &doc,
        2,
        CellShape::Native,
        1,
        OnionSpan {
            before: 2,
            after: 2,
        },
    )
    .unwrap();
    let alpha = |x: usize| ghost.rgba[x * 4 + 3];
    assert_eq!(
        [alpha(0), alpha(1), alpha(2), alpha(3), alpha(4)],
        [72, 88, 0, 88, 72]
    );
    assert_eq!(&ghost.rgba[0..3], &[88, 166, 255], "before is blue");
    assert_eq!(&ghost.rgba[16..19], &[255, 180, 84], "after is orange");
    let none = onion_image(
        &doc,
        2,
        CellShape::Native,
        1,
        OnionSpan {
            before: 0,
            after: 0,
        },
    )
    .unwrap();
    assert!(none.rgba.iter().all(|&b| b == 0));
}
