use asciitect_core::{
    Cell, Channel, ColorId, Document, Font, GlyphId, Ink, Rgb, Session, Tool, Well,
};

fn session(locked: bool) -> Session {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    let mut doc = Document::new(3, 2, font).unwrap();
    doc.layer_mut(0).unwrap().locked = locked;
    let mut session = Session::new(doc);
    session.tool = Tool::Fill;
    session.set_free_color(Well::Glyph, Rgb::new(1, 2, 3));
    session
}

#[test]
fn filling_outside_the_canvas_does_not_add_a_free_color() {
    let mut session = session(false);
    let before = session.doc().clone();
    session.pointer_down(-1, 0);
    session.pointer_up(-1, 0);
    assert_eq!(session.doc(), &before);
    assert_eq!(session.revision(), 0);
    assert!(!session.can_undo());
}

#[test]
fn filling_a_locked_layer_does_not_add_a_free_color() {
    let mut session = session(true);
    let before = session.doc().clone();
    session.pointer_down(0, 0);
    session.pointer_up(0, 0);
    assert_eq!(session.doc(), &before);
    assert_eq!(session.revision(), 0);
    assert!(!session.can_undo());
}

#[test]
fn filling_empty_with_empty_leaves_an_unused_free_foreground_unregistered() {
    let mut session = session(false);
    session.brush.glyph = None;
    let before = session.doc().clone();
    session.pointer_down(0, 0);
    session.pointer_up(0, 0);
    assert_eq!(session.doc(), &before);
    assert_eq!(session.revision(), 0);
    assert!(!session.can_undo());
}

#[test]
fn filling_an_identical_cell_preserves_redo() {
    let mut session = session(false);
    session.set_brush_color(Well::Glyph, ColorId(0));
    session.pointer_down(0, 0);
    session.pointer_up(0, 0);
    session.undo();
    session.brush.glyph = None;
    let revision = session.revision();
    session.pointer_down(0, 0);
    session.pointer_up(0, 0);
    assert_eq!(session.revision(), revision);
    assert!(session.can_redo());
    assert!(
        session
            .doc()
            .cel(0, 0)
            .unwrap()
            .cells()
            .iter()
            .all(|cell| *cell == Cell::EMPTY)
    );
}

#[test]
fn filling_with_a_used_free_color_registers_it_and_undo_restores_the_cells() {
    let mut session = session(false);
    let colors = session.doc().palette.len();
    session.pointer_down(0, 0);
    session.pointer_up(0, 0);
    assert_eq!(session.doc().palette.len(), colors + 1);
    assert!(
        session
            .doc()
            .cel(0, 0)
            .unwrap()
            .cells()
            .iter()
            .all(|cell| cell.ink.is_some())
    );
    session.undo();
    assert!(
        session
            .doc()
            .cel(0, 0)
            .unwrap()
            .cells()
            .iter()
            .all(|cell| *cell == Cell::EMPTY)
    );
}

const MODEL: Cell = Cell {
    ink: Some(Ink {
        glyph: GlyphId(1),
        fg: ColorId(1),
    }),
    bg: None,
};

/// What the fill paints in `world`: the `@` glyph in the color 2.
const PAINTED: Cell = Cell {
    ink: Some(Ink {
        glyph: GlyphId(2),
        fg: ColorId(2),
    }),
    bg: None,
};

/// A 4 x 2 document of three frames and two layers, the second selected on frame 1, with the
/// model cell on that cel at (0, 0) and (3, 1) and on frame 0 of that layer at (2, 0).
fn world() -> Session {
    world_with(|_| {})
}

/// `world`, with the document first changed by `prepare`.
fn world_with(prepare: impl FnOnce(&mut Document)) -> Session {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    font.insert(GlyphId(2), Some('@'), vec![true]).unwrap();
    let mut doc = Document::new(4, 2, font).unwrap();
    doc.add_layer("two");
    doc.add_frame(100);
    doc.add_frame(100);
    for (frame, x, y) in [(1, 0, 0), (1, 3, 1), (0, 2, 0)] {
        doc.cel_mut(1, frame).unwrap().set(x, y, MODEL);
    }
    prepare(&mut doc);
    let mut session = Session::new(doc);
    session.tool = Tool::Fill;
    session.set_layer(1);
    session.set_frame(1);
    session.brush.glyph = Some(GlyphId(2));
    session.set_brush_color(Well::Glyph, ColorId(2));
    session
}

fn cel(session: &Session, frame: usize) -> Vec<Cell> {
    session.doc().cel(1, frame).unwrap().cells().to_vec()
}

fn click(session: &mut Session, x: i32, y: i32) {
    session.pointer_down(x, y);
    session.pointer_up(x, y);
}

#[test]
fn everywhere_replaces_matching_cells_that_do_not_touch() {
    let mut session = world();
    session.fill.everywhere = true;
    let other_frame = cel(&session, 0);
    click(&mut session, 0, 0);
    let cells = session.doc().cel(1, 1).unwrap();
    assert_eq!(cells.get(0, 0), Some(PAINTED));
    assert_eq!(cells.get(3, 1), Some(PAINTED));
    assert_eq!(cel(&session, 0), other_frame);
}

#[test]
fn all_frames_is_one_step_that_returns_to_its_frame_and_layer() {
    // Frame 2 matches too, so the last frame written differs from the frame the fill started
    // on: without the group's home, the undo and the redo would show frame 2.
    let mut session = world_with(|doc| {
        doc.cel_mut(1, 2).unwrap().set(1, 1, MODEL);
    });
    session.fill.everywhere = true;
    session.fill.all_frames = true;
    let before = session.doc().clone();
    click(&mut session, 0, 0);
    let after = session.doc().clone();
    assert_eq!(session.doc().cel(1, 0).unwrap().get(2, 0), Some(PAINTED));
    assert_eq!(session.doc().cel(1, 1).unwrap().get(3, 1), Some(PAINTED));
    assert_eq!(session.doc().cel(1, 2).unwrap().get(1, 1), Some(PAINTED));
    session.set_layer(0);
    session.set_frame(2);
    session.undo();
    assert_eq!((session.layer(), session.frame()), (1, 1));
    assert_eq!(session.doc(), &before);
    assert!(!session.can_undo());
    session.set_frame(0);
    session.redo();
    assert_eq!((session.layer(), session.frame()), (1, 1));
    assert_eq!(session.doc(), &after);
}

#[test]
fn all_frames_counts_only_with_everywhere() {
    let mut session = world();
    session.fill.all_frames = true;
    let other_frame = cel(&session, 0);
    click(&mut session, 0, 0);
    let cells = session.doc().cel(1, 1).unwrap();
    assert_eq!(cells.get(0, 0), Some(PAINTED));
    assert_eq!(
        cells.get(3, 1),
        Some(MODEL),
        "the far cell is not in the area"
    );
    assert_eq!(cel(&session, 0), other_frame);
}

#[test]
fn a_fill_that_changes_nothing_does_nothing_on_any_frame() {
    let mut session = world();
    session.tool = Tool::Pencil;
    click(&mut session, 1, 1);
    session.undo();
    session.tool = Tool::Fill;
    assert!(session.can_redo());
    session.toggle_channel(Channel::Color);
    session.toggle_channel(Channel::Background);
    session.brush.glyph = Some(GlyphId(1));
    session.set_free_color(Well::Background, Rgb::new(9, 9, 9));
    session.fill.everywhere = true;
    session.fill.all_frames = true;
    let (revision, colors) = (session.revision(), session.doc().palette.len());
    let before = session.doc().clone();
    click(&mut session, 0, 0);
    assert_eq!(session.revision(), revision);
    assert_eq!(session.doc().palette.len(), colors);
    assert_eq!(session.doc(), &before);
    assert!(session.can_redo());
}

#[test]
fn a_locked_layer_refuses_every_frame() {
    let mut session = world_with(|doc| doc.layer_mut(1).unwrap().locked = true);
    session.fill.everywhere = true;
    session.fill.all_frames = true;
    let before = session.doc().clone();
    click(&mut session, 0, 0);
    assert_eq!(session.doc(), &before);
    assert_eq!(session.revision(), 0);
    assert!(!session.can_undo());
}

#[test]
fn fill_compares_by_the_masked_channels() {
    let other_glyph = Cell {
        ink: Some(Ink {
            glyph: GlyphId(2),
            fg: ColorId(1),
        }),
        bg: None,
    };
    let other_color = Cell {
        ink: Some(Ink {
            glyph: GlyphId(1),
            fg: ColorId(3),
        }),
        bg: None,
    };
    let mut session = world_with(|doc| {
        let grid = doc.cel_mut(1, 1).unwrap();
        grid.set(1, 0, other_glyph);
        grid.set(2, 0, other_color);
    });
    session.toggle_channel(Channel::Glyph);
    session.toggle_channel(Channel::Background);
    click(&mut session, 0, 0);
    let cells = session.doc().cel(1, 1).unwrap();
    let recolored = |glyph| Cell {
        ink: Some(Ink {
            glyph: GlyphId(glyph),
            fg: ColorId(2),
        }),
        bg: None,
    };
    assert_eq!(cells.get(0, 0), Some(recolored(1)));
    assert_eq!(cells.get(1, 0), Some(recolored(2)));
    assert_eq!(cells.get(2, 0), Some(other_color));
}
