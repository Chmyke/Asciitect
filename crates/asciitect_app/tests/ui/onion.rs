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
    let ghost = onion_image(&doc, 1, CellShape::Native, 1, OnionSpan::default(), None).unwrap();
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
        let whole = onion_image(
            &doc,
            frame,
            CellShape::Native,
            1,
            OnionSpan::default(),
            None,
        )
        .unwrap();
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
            None,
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
        None,
    )
    .unwrap();
    let alpha = |x: usize| ghost.rgba[x * 4 + 3];
    assert_eq!(
        [alpha(0), alpha(1), alpha(2), alpha(3), alpha(4)],
        [90, 128, 0, 128, 90]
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
        None,
    )
    .unwrap();
    assert!(none.rgba.iter().all(|&b| b == 0));
}

#[test]
fn the_ghosts_of_a_layer_in_solo_come_from_that_layer_alone() {
    let mut doc = Document::new(3, 1, Font::new(1, 1).unwrap()).unwrap();
    doc.add_frame(100);
    doc.add_frame(100);
    let top = doc.add_layer("Top");
    let color = |id| Cell {
        ink: None,
        bg: Some(ColorId(id)),
    };
    doc.cel_mut(0, 0).unwrap().set(0, 0, color(1));
    doc.cel_mut(top, 2).unwrap().set(2, 0, color(2));
    let span = OnionSpan::default();
    let ghosts = |only| {
        let image = onion_image(&doc, 1, CellShape::Native, 1, span, only).unwrap();
        [0, 1, 2].map(|x| image.rgba[x * 4 + 3] != 0)
    };
    assert_eq!(ghosts(None), [true, false, true], "every layer");
    assert_eq!(ghosts(Some(0)), [true, false, false], "the layer in solo");
    assert_eq!(ghosts(Some(top)), [false, false, true], "the other one");
}

#[test]
fn painting_a_moving_drawing_mends_the_ghost_of_the_other_frames_of_its_block() {
    use asciitect_app::animation::onion_region;
    use asciitect_core::{
        CellChange, DocumentParts, Frame, Grid, Layer, Mirror, Motion, Op, Palette, Property,
        Value, apply,
    };
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    // One drawing behind both frames; the layer is one cell further right at frame 1.
    let mut motion = Motion::default();
    assert!(motion.set(Property::Position, Some(0), Value::Point((0, 0))));
    assert!(motion.set(Property::Position, Some(1), Value::Point((1, 0))));
    let mut doc = Document::from_parts(DocumentParts {
        cols: 4,
        rows: 1,
        palette: Palette::resurrect_64(),
        font,
        cell_shape: CellShape::Native,
        mirror: Mirror::OFF,
        layers: vec![Layer {
            name: "Layer 1".into(),
            visible: true,
            locked: false,
            group: None,
            depth: 0,
            motion: Box::new(motion),
        }],
        frames: vec![Frame { duration_ms: 100 }; 2],
        cels: vec![Grid::new(4, 1)],
        slots: Some(vec![0, 0]),
        tags: Vec::new(),
    })
    .unwrap();
    let span = OnionSpan::default();
    let ghost = |doc: &Document| onion_image(doc, 0, CellShape::Native, 1, span, None).unwrap();
    let mut shown = ghost(&doc);
    let stroke = Op::SetCells {
        layer: 0,
        frame: 0,
        changes: vec![CellChange {
            x: 0,
            y: 0,
            cell: Cell {
                ink: Some(Ink {
                    glyph: GlyphId(1),
                    fg: ColorId(1),
                }),
                bg: None,
            },
        }],
    };
    let dirty = apply(&mut doc, &stroke).unwrap().dirty;
    // What the canvas does: mend the regions the edit names, and those alone.
    for rect in dirty.regions(doc.cols(), doc.rows()) {
        let (x, y, part) = onion_region(&doc, 0, rect, CellShape::Native, 1, span, None).unwrap();
        for row in 0..part.height as usize {
            let from = row * part.width as usize * 4;
            let to = ((y as usize + row) * shown.width as usize + x as usize) * 4;
            shown.rgba[to..to + part.width as usize * 4]
                .copy_from_slice(&part.rgba[from..from + part.width as usize * 4]);
        }
    }
    let fresh = ghost(&doc);
    assert!(fresh.rgba[7] > 0, "frame 1 shows the stroke one cell right");
    assert_eq!(shown.rgba, fresh.rgba, "the ghost of frame 1 is mended");
}

/// The "thumbnails of the next frames" of the spec are the onion skin's ghosts: the app keeps no
/// thumbnail cache (the export dialog renders its own when it opens), so the onion skin is the
/// only picture of other frames to refresh. The Wave after Trails is what makes the test fail
/// when an edit dirties its cell only: Trails alone leaves the earlier cells where they were
/// drawn, inside the region mended; the Wave shows them at frame 1 two cells away, outside it.
#[test]
fn an_edit_under_trails_refreshes_the_thumbnails_of_the_next_frames() {
    use asciitect_app::animation::onion_region;
    use asciitect_core::effects::{Effect, ParamValue, at};
    use asciitect_core::{CellChange, LiveEffect, Op, apply};
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    let mut doc = Document::new(8, 4, font).unwrap();
    for _ in 1..4 {
        doc.add_frame(100);
    }
    // Trails as long as they go, then a wave that leaves row 2 in place at frame 0 and moves it
    // two cells right at frame 1: what frame 0 holds is left behind in the next frames, and the
    // wave shows it there elsewhere than the cell drawn.
    let mut wave = LiveEffect::new(Effect::Wave);
    for (index, value) in [
        (at::wave::AMPLITUDE, 2),
        (at::wave::WAVELENGTH, 4),
        (at::wave::SPEED, 100),
    ] {
        assert!(wave.set(index, None, ParamValue::Number(value)));
    }
    let mut trails = LiveEffect::new(Effect::Trails);
    assert!(trails.set(at::trails::LENGTH, None, ParamValue::Number(8)));
    // Solid: every cell of the trail shows.
    assert!(trails.set(at::trails::FADE, None, ParamValue::Choice(0)));
    doc.layer_mut(0).unwrap().motion.effects = vec![trails, wave];
    let span = OnionSpan {
        before: 0,
        after: 3,
    };
    let ghost = |doc: &Document| onion_image(doc, 0, CellShape::Native, 1, span, None).unwrap();
    let mut shown = ghost(&doc);
    let stroke = Op::SetCells {
        layer: 0,
        frame: 0,
        changes: vec![CellChange {
            x: 1,
            y: 2,
            cell: Cell {
                ink: Some(Ink {
                    glyph: GlyphId(1),
                    fg: ColorId(1),
                }),
                bg: None,
            },
        }],
    };
    let dirty = apply(&mut doc, &stroke).unwrap().dirty;
    // What the canvas does: mend the regions the edit names, and those alone.
    for rect in dirty.regions(doc.cols(), doc.rows()) {
        let (x, y, part) = onion_region(&doc, 0, rect, CellShape::Native, 1, span, None).unwrap();
        for row in 0..part.height as usize {
            let from = row * part.width as usize * 4;
            let to = ((y as usize + row) * shown.width as usize + x as usize) * 4;
            shown.rgba[to..to + part.width as usize * 4]
                .copy_from_slice(&part.rgba[from..from + part.width as usize * 4]);
        }
    }
    let fresh = ghost(&doc);
    assert!(
        fresh.rgba.chunks(4).any(|pixel| pixel[3] != 0),
        "the next frames show the trail of the stroke"
    );
    assert_eq!(
        shown.rgba, fresh.rgba,
        "the ghosts of the next frames are mended"
    );
}
