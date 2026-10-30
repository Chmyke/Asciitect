//! A converted layer joins the drawing with its colours as one undo step, exactly as previewed,
//! and an undo that takes the colours back leaves nothing naming a colour that is gone.

use asciitect_core::{
    Cell, ColorId, DocError, Document, Font, Frame, GlyphId, Grid, Ink, Layer, NewLayer, Op,
    OpError, Refused, Rgb, Session, Tool, Well, apply, layer_name,
};

const ORANGE: Rgb = Rgb::new(201, 102, 3);
const PLUM: Rgb = Rgb::new(90, 4, 77);

/// A 4 x 3 drawing of two 100 ms frames, with one painted cell on its only layer.
fn drawing() -> Document {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(35), Some('#'), vec![true]).unwrap();
    font.insert(GlyphId(65), Some('A'), vec![true]).unwrap();
    let mut doc = Document::new(4, 3, font).unwrap();
    doc.add_frame(100);
    doc.cel_mut(0, 0)
        .unwrap()
        .set(0, 0, cell(35, ColorId(2), None));
    doc
}

fn cell(glyph: u32, fg: ColorId, bg: Option<ColorId>) -> Cell {
    Cell {
        ink: Some(Ink {
            glyph: GlyphId(glyph),
            fg,
        }),
        bg,
    }
}

/// A layer of `frames` cels for `doc`, adding ORANGE and PLUM: each cel writes one cell of a new
/// colour, on the background of the other.
fn converted(doc: &Document, frames: usize, new_frames: Vec<u32>) -> NewLayer {
    let len = doc.palette.len();
    let (orange, plum) = (ColorId(len as u32), ColorId(len as u32 + 1));
    let cels = (0..frames)
        .map(|frame| {
            let mut grid = Grid::new(doc.cols(), doc.rows());
            grid.set(frame as i32 % 4, 1, cell(65, orange, Some(plum)));
            grid
        })
        .collect();
    NewLayer {
        name: "sunset".to_owned(),
        colors: vec![ORANGE, PLUM],
        cels,
        new_frames,
        palette_len: len,
    }
}

#[test]
fn applying_gives_exactly_the_previewed_drawing() {
    let before = drawing();
    let layer = converted(&before, 2, Vec::new());
    let preview = before.with_new_layer(&layer).unwrap();
    let mut session = Session::new(before.clone());
    session.apply_conversion(layer).unwrap();
    assert_eq!(*session.doc(), preview);
    assert_eq!(
        before.with_new_layer(&converted(&before, 4, vec![70, 30])),
        {
            let mut s = Session::new(before.clone());
            s.apply_conversion(converted(&before, 4, vec![70, 30]))
                .unwrap();
            Ok(s.doc().clone())
        },
        "with frames to add too"
    );
}

#[test]
fn one_undo_takes_back_the_layer_the_frames_and_the_colours() {
    let before = drawing();
    let mut session = Session::new(before.clone());
    let start = session.doc().clone();
    session
        .apply_conversion(converted(&start, 4, vec![70, 30]))
        .unwrap();
    let applied = session.doc().clone();
    assert_eq!(applied.palette.len(), start.palette.len() + 2);
    session.undo();
    assert_eq!(*session.doc(), start, "palette included");
    assert!(!session.can_undo());
    session.redo();
    assert_eq!(*session.doc(), applied);
}

#[test]
fn the_new_layer_is_on_top_visible_and_named() {
    let mut before = drawing();
    before.add_layer("Top");
    before.layer_mut(1).unwrap().locked = true;
    let mut session = Session::new(before.clone());
    session
        .apply_conversion(converted(&before, 2, Vec::new()))
        .unwrap();
    let doc = session.doc();
    assert_eq!(doc.layers().len(), 3);
    assert_eq!(
        doc.layers()[2],
        Layer {
            name: "sunset".to_owned(),
            visible: true,
            locked: false,
            group: None,
            depth: 0,
            motion: Box::default(),
        }
    );
    assert_eq!(doc.layers()[..2], before.layers()[..]);
    let orange = ColorId(before.palette.len() as u32);
    assert_eq!(
        doc.cel(2, 1).unwrap().get(1, 1).unwrap().ink.unwrap().fg,
        orange
    );
    assert_eq!(doc.palette.get(orange), Some(ORANGE));
    assert_eq!(
        doc.cel(0, 0),
        before.cel(0, 0),
        "the other cels are untouched"
    );
    assert_eq!(session.layer(), 2, "the new layer is the one being edited");
}

#[test]
fn a_layer_name_is_cut_to_64_characters_in_the_preview_and_in_the_apply() {
    let before = drawing();
    // Characters, not bytes: each is two bytes long.
    let long: String = ('a'..='z').chain('A'..='Z').cycle().take(70).collect();
    let accented = "é".repeat(70);
    for (name, expected) in [
        (long.clone(), long.chars().take(64).collect::<String>()),
        (accented.clone(), "é".repeat(64)),
        ("é".repeat(64), "é".repeat(64)),
    ] {
        let layer = NewLayer {
            name,
            ..converted(&before, 2, Vec::new())
        };
        let preview = before.with_new_layer(&layer).unwrap();
        assert_eq!(preview.layers()[1].name, expected);
        let mut session = Session::new(before.clone());
        session.apply_conversion(layer).unwrap();
        assert_eq!(*session.doc(), preview);
    }
}

#[test]
fn the_cut_of_a_layer_name_is_one_public_function() {
    let long = "Wide name of a picture ".repeat(11);
    assert!(long.chars().count() > 250);
    let cut = layer_name(&long);
    assert_eq!(cut, long.chars().take(64).collect::<String>());
    assert_eq!(layer_name(&"é".repeat(250)), "é".repeat(64));
    assert_eq!(layer_name("dance"), "dance");
    let before = drawing();
    let layer = NewLayer {
        name: long,
        ..converted(&before, 2, Vec::new())
    };
    let applied = before.with_new_layer(&layer).unwrap();
    assert_eq!(applied.layers()[1].name, cut, "the edits cut with it");
}

#[test]
fn one_frame_of_a_drawing_holds_that_frame_alone() {
    let mut before = drawing();
    before.add_layer("Top");
    for _ in 0..298 {
        before.add_frame(40);
    }
    assert_eq!(before.frames().len(), 300);
    before
        .cel_mut(1, 7)
        .unwrap()
        .set(2, 2, cell(65, ColorId(3), None));
    let one = before.one_frame(7);
    assert_eq!(one.frames(), [Frame { duration_ms: 40 }]);
    assert_eq!(
        one.cels().len(),
        2,
        "one cel a layer, nothing of the other frames"
    );
    assert_eq!(one.cel(0, 0), before.cel(0, 7));
    assert_eq!(one.cel(1, 0), before.cel(1, 7));
    assert_eq!(one.layers(), before.layers());
    assert_eq!(one.palette, before.palette);
    assert!(one.validate().is_ok());
    // A frame the drawing does not have yet is empty on every layer.
    let past = before.one_frame(300);
    assert_eq!(past.cels(), [Grid::new(4, 3), Grid::new(4, 3)]);
    // Frame 7 with a layer is frame 7 of the drawing with that layer.
    let mut whole = converted(&before, 300, Vec::new());
    let cel = whole.cels[7].clone();
    let applied = before.with_new_layer(&whole).unwrap();
    whole.cels = vec![cel];
    let alone = one.with_new_layer(&whole).unwrap();
    assert_eq!(alone.cels(), &applied.cels()[7 * 3..8 * 3]);
    assert_eq!(alone.palette, applied.palette);
    assert_eq!(alone.layers(), applied.layers());
}

#[test]
fn missing_frames_are_added_with_their_durations() {
    let before = drawing();
    let mut session = Session::new(before.clone());
    session
        .apply_conversion(converted(&before, 4, vec![70, 30]))
        .unwrap();
    let doc = session.doc();
    let durations: Vec<u32> = doc.frames().iter().map(|f| f.duration_ms).collect();
    assert_eq!(
        durations,
        [100, 100, 70, 30],
        "the existing frames keep theirs"
    );
    let empty = Grid::new(4, 3);
    assert_eq!(
        doc.cel(0, 2),
        Some(&empty),
        "an existing layer is empty there"
    );
    assert_eq!(doc.cel(0, 3), Some(&empty));
    assert_eq!(
        doc.cel(1, 3).unwrap().get(3, 1).unwrap().ink.unwrap().glyph,
        GlyphId(65),
        "cel 3 of the layer is in frame 3"
    );
    assert_eq!(doc.frames()[3], Frame { duration_ms: 30 });
}

#[test]
fn a_conversion_that_passes_the_cell_budget_is_refused_and_changes_nothing() {
    let before = drawing();
    // Two layers of four frames of 4 x 3 cells: one cell short of what the budget allows.
    let mut session = Session::new(before.clone());
    session.set_cell_budget(2 * 4 * 4 * 3 - 1);
    let (doc, state) = (session.doc().clone(), session.state_id());
    assert_eq!(
        session.apply_conversion(converted(&before, 4, vec![70, 30])),
        Err(DocError::TooManyCells {
            cells: 2 * 4 * 4 * 3,
            limit: 2 * 4 * 4 * 3 - 1,
        })
    );
    assert_eq!(*session.doc(), doc);
    assert_eq!(session.state_id(), state, "nothing is recorded");
    assert_eq!(
        session.refused(),
        Some(Refused::TooManyCells {
            cells: 2 * 4 * 4 * 3,
            limit: 2 * 4 * 4 * 3 - 1,
        })
    );
    // At the budget, the layer and its frames come in.
    session.set_cell_budget(2 * 4 * 4 * 3);
    session
        .apply_conversion(converted(&before, 4, vec![70, 30]))
        .unwrap();
    assert_eq!(session.doc().layers().len(), 2);
    assert_eq!(session.doc().frames().len(), 4);
}

#[test]
fn a_layer_computed_for_another_drawing_is_refused() {
    let before = drawing();
    let layer = converted(&before, 2, Vec::new());
    let mut session = Session::new(before.clone());
    // The palette grows between the conversion and Apply.
    session.set_free_color(Well::Glyph, Rgb::new(1, 2, 3));
    session.pointer_down(3, 2);
    session.pointer_up(3, 2);
    let (doc, state) = (session.doc().clone(), session.state_id());
    assert_eq!(
        session.apply_conversion(layer.clone()),
        Err(DocError::Outdated)
    );
    assert_eq!(*session.doc(), doc);
    assert_eq!(session.state_id(), state, "nothing is recorded");
    assert_eq!(
        session.doc().with_new_layer(&layer),
        Err(DocError::Outdated)
    );

    let mut wrong_size = converted(&before, 2, Vec::new());
    wrong_size.cels[1] = Grid::new(5, 3);
    assert_eq!(before.with_new_layer(&wrong_size), Err(DocError::Outdated));
    for (frames, new_frames) in [(3, vec![]), (1, vec![]), (2, vec![50]), (1, vec![50, 50])] {
        let layer = converted(&before, frames, new_frames.clone());
        assert_eq!(
            before.with_new_layer(&layer),
            Err(DocError::Outdated),
            "{frames} cels, {new_frames:?}"
        );
    }
    let mut stray = converted(&before, 2, Vec::new());
    stray.cels[0].set(2, 2, cell(35, ColorId(66), None));
    assert_eq!(
        before.with_new_layer(&stray),
        Err(DocError::UnknownColor(ColorId(66)))
    );
    stray.cels[0].set(2, 2, cell(7, ColorId(1), None));
    assert_eq!(
        before.with_new_layer(&stray),
        Err(DocError::UnknownGlyph(GlyphId(7)))
    );
}

#[test]
fn truncating_a_palette_still_in_use_is_refused() {
    let mut doc = drawing();
    let len = doc.palette.len();
    let appended = apply(
        &mut doc,
        &Op::AppendColors {
            colors: vec![ORANGE, PLUM],
        },
    )
    .unwrap();
    assert_eq!(appended.inverse, Op::TruncatePalette { len });
    let plum = ColorId(len as u32 + 1);
    doc.cel_mut(0, 1)
        .unwrap()
        .set(2, 2, cell(35, ColorId(0), Some(plum)));
    let before = doc.clone();
    assert_eq!(
        apply(&mut doc, &Op::TruncatePalette { len }).unwrap_err(),
        OpError::ColorInUse(plum)
    );
    assert_eq!(doc, before);
    assert!(apply(&mut doc, &Op::TruncatePalette { len: len + 3 }).is_err());
    assert_eq!(doc, before);

    doc.cel_mut(0, 1).unwrap().set(2, 2, Cell::EMPTY);
    let truncated = apply(&mut doc, &Op::TruncatePalette { len }).unwrap();
    assert_eq!(doc.palette.len(), len);
    assert_eq!(
        truncated.inverse,
        Op::AppendColors {
            colors: vec![ORANGE, PLUM]
        }
    );
}

#[test]
fn after_an_undo_the_brush_keeps_its_look_with_free_colours() {
    let before = drawing();
    let mut session = Session::new(before.clone());
    session
        .apply_conversion(converted(&before, 2, Vec::new()))
        .unwrap();
    let len = before.palette.len() as u32;
    assert!(session.set_brush_color(Well::Glyph, ColorId(len)));
    assert!(session.set_brush_color(Well::Background, ColorId(len + 1)));
    session.undo();
    let palette = &session.doc().palette;
    assert!(
        palette.contains(session.brush.fg),
        "the brush names a colour that exists"
    );
    assert!(session.brush.bg.is_none_or(|bg| palette.contains(bg)));
    assert_eq!(session.brush_rgb(Well::Glyph), Some(ORANGE));
    assert_eq!(session.brush_rgb(Well::Background), Some(PLUM));
    assert_eq!(session.brush_entry(Well::Glyph), None, "a free colour");
    // Painting with it adds it back to the palette, as any free colour.
    session.tool = Tool::Pencil;
    session.pointer_down(3, 2);
    session.pointer_up(3, 2);
    let painted = session.doc().cel(0, 0).unwrap().get(3, 2).unwrap();
    let palette = &session.doc().palette;
    assert_eq!(palette.get(painted.ink.unwrap().fg), Some(ORANGE));
    assert_eq!(palette.get(painted.bg.unwrap()), Some(PLUM));
}

#[test]
fn after_an_undo_a_clip_with_removed_colours_is_dropped() {
    let before = drawing();
    let mut session = Session::new(before.clone());
    session
        .apply_conversion(converted(&before, 2, Vec::new()))
        .unwrap();
    session.select_all();
    session.copy();
    assert!(session.clipboard_text().is_some());
    session.undo();
    assert_eq!(
        session.clipboard_text(),
        None,
        "the clip named removed colours"
    );
    let doc = session.doc().clone();
    session.paste(0, 0);
    assert!(!session.has_floating_selection(), "nothing is pasted");
    session.commit_floating();
    assert_eq!(*session.doc(), doc);

    // A clip of colours that stay is kept.
    let mut session = Session::new(before.clone());
    session.select_all();
    session.copy();
    session
        .apply_conversion(converted(&before, 2, Vec::new()))
        .unwrap();
    session.undo();
    assert!(session.clipboard_text().is_some());
}

#[test]
fn a_colour_added_after_an_undo_never_shifts_the_colours_of_a_redo() {
    let before = drawing();
    let mut session = Session::new(before.clone());
    session
        .apply_conversion(converted(&before, 2, Vec::new()))
        .unwrap();
    session.undo();
    // The palette grows outside the history, e.g. from the colour panel.
    session.add_color(Rgb::new(9, 9, 9));
    session.redo();
    let doc = session.doc();
    doc.validate().unwrap();
    for grid in doc.cels() {
        for c in grid.cells() {
            if let Some(ink) = c.ink
                && ink.glyph == GlyphId(65)
            {
                assert_eq!(
                    doc.palette.get(ink.fg),
                    Some(ORANGE),
                    "redo shows no other colour"
                );
            }
        }
    }
}

#[test]
fn one_frame_of_a_moving_layer_shows_it_where_that_frame_does() {
    use asciitect_core::{Property, Value};
    let mut before = drawing();
    before.add_frame(100);
    before.add_frame(100);
    let motion = &mut before.layer_mut(0).unwrap().motion;
    assert!(motion.set(Property::Position, Some(0), Value::Point((0, 0))));
    assert!(motion.set(Property::Position, Some(3), Value::Point((3, 1))));
    before
        .cel_mut(0, 2)
        .unwrap()
        .set(0, 0, cell(65, ColorId(3), None));
    for frame in 0..4 {
        let one = before.one_frame(frame);
        assert_eq!(
            one.flatten(0),
            before.flatten(frame),
            "frame {frame} as the canvas shows it"
        );
        assert!(
            one.layers().iter().all(|layer| layer.motion.fits(1)),
            "no key past the only frame"
        );
    }
}
