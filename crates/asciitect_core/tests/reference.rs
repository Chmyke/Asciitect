//! The picture laid under a drawing is part of the document, and every change to it is an edit
//! that undoes exactly, but it is never part of the cells.

use std::sync::Arc;

use asciitect_core::{
    Cell, ColorId, Dirty, DocError, Document, Font, GlyphId, Ink, MAX_REFERENCE_OFFSET,
    MAX_REFERENCE_WIDTH, Op, OpError, Picture, Placement, Reference, apply,
};

/// A 6 x 4 drawing of 8 x 8 pixel cells with two painted cells, one of them with a background.
fn drawing() -> Document {
    let mut font = Font::new(8, 8).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true; 64]).unwrap();
    let mut doc = Document::new(6, 4, font).unwrap();
    let grid = doc.cel_mut(0, 0).unwrap();
    grid.set(
        1,
        1,
        Cell {
            ink: Some(Ink {
                glyph: GlyphId(1),
                fg: ColorId(15),
            }),
            bg: Some(ColorId(2)),
        },
    );
    grid.set(
        4,
        3,
        Cell {
            ink: Some(Ink {
                glyph: GlyphId(1),
                fg: ColorId(3),
            }),
            bg: None,
        },
    );
    doc
}

/// A picture of `width` by `height` pixels whose pixels all have the value `shade`.
fn picture(width: u32, height: u32, shade: u8) -> Picture {
    let rgba: Arc<[u8]> = vec![shade; width as usize * height as usize * 4].into();
    Picture::new(width, height, rgba, vec![shade, 1, 2, 3].into()).unwrap()
}

/// A picture of 40 by 20 fitted to the 48 by 32 pixels of `drawing()`.
fn reference(shade: u8) -> Reference {
    Reference::fitted(picture(40, 20, shade), 48, 32)
}

#[test]
fn a_reference_is_set_placed_and_removed_and_each_is_undone_exactly() {
    let start = drawing();
    assert_eq!(start.reference(), None);
    let mut doc = start.clone();

    let first = reference(10);
    let set = apply(
        &mut doc,
        &Op::SetReference {
            reference: Some(first.clone()),
        },
    )
    .unwrap();
    assert_eq!(doc.reference(), Some(&first));
    let after_set = doc.clone();

    let moved = first.moved(3, -4);
    assert_ne!(moved, first.placement);
    let place = apply(&mut doc, &Op::PlaceReference { placement: moved }).unwrap();
    assert_eq!(doc.reference().unwrap().placement, moved);
    assert_eq!(doc.reference().unwrap().picture, first.picture);
    let after_place = doc.clone();

    let remove = apply(&mut doc, &Op::SetReference { reference: None }).unwrap();
    assert_eq!(doc.reference(), None);

    apply(&mut doc, &remove.inverse).unwrap();
    assert_eq!(doc, after_place);
    apply(&mut doc, &place.inverse).unwrap();
    assert_eq!(doc, after_set);
    apply(&mut doc, &set.inverse).unwrap();
    assert_eq!(doc, start);
}

#[test]
fn replacing_the_reference_gives_the_first_one_back_on_undo() {
    let mut doc = drawing().with_reference(Some(reference(10))).unwrap();
    let before = doc.clone();
    let other = Reference::fitted(picture(8, 8, 200), 48, 32);
    let replaced = apply(
        &mut doc,
        &Op::SetReference {
            reference: Some(other.clone()),
        },
    )
    .unwrap();
    assert_eq!(doc.reference(), Some(&other));
    assert!(replaced.changed);
    apply(&mut doc, &replaced.inverse).unwrap();
    assert_eq!(doc, before);
}

#[test]
fn a_reference_edit_touches_no_cell_but_says_it_changed() {
    let mut doc = drawing();
    let cels = doc.cels().to_vec();
    let set = apply(
        &mut doc,
        &Op::SetReference {
            reference: Some(reference(10)),
        },
    )
    .unwrap();
    assert!(set.changed);
    assert_eq!(set.dirty, Dirty::None, "no cell is redrawn for a reference");
    let placement = doc.reference().unwrap().moved(1, 1);
    let place = apply(&mut doc, &Op::PlaceReference { placement }).unwrap();
    assert!(place.changed);
    assert_eq!(place.dirty, Dirty::None);
    let remove = apply(&mut doc, &Op::SetReference { reference: None }).unwrap();
    assert!(remove.changed);
    assert_eq!(remove.dirty, Dirty::None);
    assert_eq!(doc.cels(), cels.as_slice());
}

#[test]
fn an_edit_that_changes_nothing_says_so() {
    let mut doc = drawing().with_reference(Some(reference(10))).unwrap();
    let before = doc.clone();
    let same_placement = doc.reference().unwrap().placement;
    let placed = apply(
        &mut doc,
        &Op::PlaceReference {
            placement: same_placement,
        },
    )
    .unwrap();
    assert!(!placed.changed);
    assert_eq!(placed.dirty, Dirty::None);
    // The same reference again, even rebuilt from another buffer of the same pixels.
    let rebuilt = reference(10);
    let set = apply(
        &mut doc,
        &Op::SetReference {
            reference: Some(rebuilt),
        },
    )
    .unwrap();
    assert!(!set.changed);
    assert_eq!(doc, before);
    // Removing what is not there.
    let mut bare = drawing();
    let removed = apply(&mut bare, &Op::SetReference { reference: None }).unwrap();
    assert!(!removed.changed);
    assert_eq!(bare, drawing());
}

#[test]
fn placing_a_reference_that_is_not_there_is_refused() {
    let mut doc = drawing();
    let placement = reference(10).placement;
    assert_eq!(
        apply(&mut doc, &Op::PlaceReference { placement }).unwrap_err(),
        OpError::NoReference
    );
    assert_eq!(doc, drawing());
}

#[test]
fn an_edit_with_an_invalid_placement_is_refused_and_changes_nothing() {
    let with = drawing().with_reference(Some(reference(10))).unwrap();
    let good = with.reference().unwrap().placement;
    let invalid = [
        Placement {
            opacity: 101,
            ..good
        },
        Placement { width: 0, ..good },
        Placement {
            width: MAX_REFERENCE_WIDTH + 1,
            ..good
        },
        Placement {
            x: MAX_REFERENCE_OFFSET + 1,
            ..good
        },
        Placement {
            y: -MAX_REFERENCE_OFFSET - 1,
            ..good
        },
    ];
    for placement in invalid {
        let mut doc = with.clone();
        assert_eq!(
            apply(&mut doc, &Op::PlaceReference { placement }).unwrap_err(),
            OpError::OutOfBounds,
            "{placement:?}"
        );
        assert_eq!(doc, with);
        // The same placement carried by a whole reference, over another one, or over none.
        let reference = Reference {
            placement,
            ..reference(77)
        };
        let set = Op::SetReference {
            reference: Some(reference),
        };
        assert_eq!(apply(&mut doc, &set).unwrap_err(), OpError::OutOfBounds);
        assert_eq!(doc, with);
        let mut bare = drawing();
        assert_eq!(apply(&mut bare, &set).unwrap_err(), OpError::OutOfBounds);
        assert_eq!(bare, drawing());
    }
}

#[test]
fn a_reference_is_never_part_of_a_flattened_frame() {
    let without = drawing();
    let with = drawing().with_reference(Some(reference(255))).unwrap();
    assert_ne!(with, without, "the documents differ by the reference");
    assert_eq!(with.flatten(0), without.flatten(0));
    assert!(with.flatten(0).is_some());
    assert_eq!(with.flatten_cell(0, 1, 1), without.flatten_cell(0, 1, 1));
    assert_eq!(with.flatten_cell(0, 0, 0), without.flatten_cell(0, 0, 0));
    assert_eq!(with.cels(), without.cels());
    // Hidden or shown, at full opacity or none, the cells say the same.
    for (opacity, visible) in [(0, true), (100, true), (100, false)] {
        let mut doc = with.clone();
        let placement = Placement {
            opacity,
            visible,
            ..with.reference().unwrap().placement
        };
        apply(&mut doc, &Op::PlaceReference { placement }).unwrap();
        assert_eq!(doc.flatten(0), without.flatten(0));
    }
}

#[test]
fn a_document_with_an_invalid_placement_is_refused() {
    let good = reference(10);
    assert!(drawing().with_reference(Some(good.clone())).is_ok());
    for placement in [
        Placement {
            opacity: 101,
            ..good.placement
        },
        Placement {
            width: 0,
            ..good.placement
        },
        Placement {
            width: MAX_REFERENCE_WIDTH + 1,
            ..good.placement
        },
        Placement {
            x: i32::MAX,
            ..good.placement
        },
    ] {
        let reference = Reference {
            placement,
            ..good.clone()
        };
        assert_eq!(
            drawing().with_reference(Some(reference)).unwrap_err(),
            DocError::BadPlacement,
            "{placement:?}"
        );
    }
}

#[test]
fn a_document_can_have_its_reference_set_and_taken_away_when_built() {
    let doc = drawing().with_reference(Some(reference(10))).unwrap();
    assert!(doc.reference().is_some());
    assert_eq!(doc.validate(), Ok(()));
    let bare = doc.with_reference(None).unwrap();
    assert_eq!(bare, drawing());
}
