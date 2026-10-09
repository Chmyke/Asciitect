use asciitect_core::{Cell, ColorId, Dirty, Document, Font, GlyphId, Ink, Session};
use asciitect_render::{Image, render_frame, render_region};

fn update_regions(image: &mut Image, doc: &Document, frame: usize, dirty: Dirty) {
    for region in dirty.regions(doc.cols(), doc.rows()) {
        let patch = render_region(doc, frame, region, 1).unwrap();
        let left = region.x * doc.font.cell_w();
        let top = region.y * doc.font.cell_h();
        for y in 0..patch.height {
            let target = (((top + y) * image.width + left) * 4) as usize;
            let source = (y * patch.width * 4) as usize;
            let bytes = (patch.width * 4) as usize;
            image.rgba[target..target + bytes].copy_from_slice(&patch.rgba[source..source + bytes]);
        }
    }
}

#[test]
fn sparse_glyph_edit_patches_match_full_render_on_edit_undo_and_redo() {
    let edited = GlyphId(1);
    let mut font = Font::new(2, 2).unwrap();
    font.insert(edited, Some('A'), vec![false; 4]).unwrap();
    font.insert(GlyphId(2), Some('B'), vec![true; 4]).unwrap();
    let mut doc = Document::new(160, 160, font).unwrap();
    let top = doc.add_layer("Cover");
    let second = doc.add_frame(100);
    let cell = Cell {
        ink: Some(Ink {
            glyph: edited,
            fg: ColorId(9),
        }),
        bg: Some(ColorId(0)),
    };
    for (layer, frame, x, y) in [(0, 0, 1, 2), (top, 0, 159, 159), (0, second, 81, 82)] {
        doc.cel_mut(layer, frame).unwrap().set(x, y, cell);
    }
    doc.cel_mut(top, 0).unwrap().set(
        1,
        2,
        Cell {
            ink: None,
            bg: Some(ColorId(1)),
        },
    );
    doc.cel_mut(0, 0).unwrap().set(
        80,
        70,
        Cell {
            ink: Some(Ink {
                glyph: GlyphId(2),
                fg: ColorId(9),
            }),
            bg: None,
        },
    );
    let mut images: Vec<_> = (0..2)
        .map(|frame| render_frame(&doc, frame, 1).unwrap())
        .collect();
    let mut session = Session::new(doc);
    session.take_dirty();
    session.begin_glyph_stroke(edited, 0, 0, true);
    session.drag_glyph_stroke(1, 1);
    for step in 0..3 {
        if step == 1 {
            session.undo();
        } else if step == 2 {
            session.redo();
        }
        let dirty = session.take_dirty();
        assert!(dirty.regions(160, 160).map(|r| r.w * r.h).sum::<u32>() < 160 * 160 / 4);
        for (frame, image) in images.iter_mut().enumerate() {
            update_regions(image, session.doc(), frame, dirty);
            assert_eq!(
                *image,
                render_frame(session.doc(), frame, 1).unwrap(),
                "frame {frame}, history step {step}"
            );
        }
    }
}
