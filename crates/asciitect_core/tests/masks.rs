//! Every tool that writes goes through the channel masks, and so do their previews.

use asciitect_core::{
    Brush, Cell, Channel, ColorId, Document, Font, GlyphId, Ink, Look, Mask, Mirror, Reflection,
    Rgb, Session, Tool, Well,
};

const HASH: GlyphId = GlyphId(35);
const LETTER: GlyphId = GlyphId(65);

/// The cell the tests aim at.
const TARGET: (i32, i32) = (2, 1);

/// What the target cell holds before anything is written.
fn original() -> Cell {
    Cell {
        ink: Some(Ink {
            glyph: LETTER,
            fg: ColorId(1),
        }),
        bg: Some(ColorId(2)),
    }
}

/// What the brush of `session` paints.
fn brush() -> Brush {
    Brush {
        glyph: Some(HASH),
        fg: ColorId(4),
        bg: Some(ColorId(5)),
    }
}

/// A 6 x 4 drawing with `original()` at `TARGET`, a `#` and `A` font, and `brush()` in hand.
fn session() -> Session {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(HASH, Some('#'), vec![true]).unwrap();
    font.insert(LETTER, Some('A'), vec![true]).unwrap();
    let mut doc = Document::new(6, 4, font).unwrap();
    doc.cel_mut(0, 0)
        .unwrap()
        .set(TARGET.0, TARGET.1, original());
    let mut session = Session::new(doc);
    session.brush = brush();
    session
}

/// The seven non-empty masks.
fn masks() -> Vec<Mask> {
    (1..8u8)
        .map(|bits| {
            Mask::new(bits & 1 != 0, bits & 2 != 0, bits & 4 != 0).expect("a non-empty mask")
        })
        .collect()
}

/// A session whose mask is `mask`, reached by switching channels off.
fn session_with(mask: Mask) -> Session {
    let mut session = session();
    for channel in [Channel::Glyph, Channel::Color, Channel::Background] {
        if !mask.has(channel) {
            assert!(session.toggle_channel(channel));
        }
    }
    assert_eq!(session.mask(), mask);
    session
}

fn cell_at(session: &Session, (x, y): (i32, i32)) -> Cell {
    session.doc().cel(0, 0).unwrap().get(x, y).unwrap()
}

fn click(session: &mut Session, (x, y): (i32, i32)) {
    session.pointer_down(x, y);
    session.pointer_up(x, y);
}

/// A cell of the drawing as the screen shows it.
fn screen_look(session: &Session, cell: Cell) -> Look<Rgb> {
    let palette = &session.doc().palette;
    Look {
        ink: cell
            .ink
            .map(|ink| (ink.glyph, palette.get(ink.fg).unwrap())),
        bg: cell.bg.map(|id| palette.get(id).unwrap()),
    }
}

#[test]
fn every_writing_tool_respects_the_mask() {
    for mask in masks() {
        let painted = Cell::from(mask.paint(Look::from(original()), brush()));
        let erased = Cell::from(mask.erase(Look::from(original())));
        for tool in [
            Tool::Pencil,
            Tool::Line,
            Tool::Rect,
            Tool::Ellipse,
            Tool::Fill,
        ] {
            for filled in [false, true] {
                let mut s = session_with(mask);
                s.filled = filled;
                s.set_tool(tool);
                click(&mut s, TARGET);
                assert_eq!(
                    cell_at(&s, TARGET),
                    painted,
                    "{tool:?} filled={filled} under {mask:?}"
                );
            }
        }
        let mut s = session_with(mask);
        s.set_tool(Tool::Text);
        click(&mut s, TARGET);
        s.type_char('#');
        assert_eq!(cell_at(&s, TARGET), painted, "Text under {mask:?}");

        let mut s = session_with(mask);
        s.set_tool(Tool::Eraser);
        click(&mut s, TARGET);
        assert_eq!(cell_at(&s, TARGET), erased, "Eraser under {mask:?}");

        let mut s = session_with(mask);
        s.set_tool(Tool::Text);
        click(&mut s, (TARGET.0 + 1, TARGET.1));
        s.text_backspace();
        assert_eq!(cell_at(&s, TARGET), erased, "Backspace under {mask:?}");
    }
}

#[test]
fn the_preview_shows_what_will_be_written() {
    let free_fg = Rgb::new(3, 251, 17);
    let free_bg = Rgb::new(9, 8, 250);
    for mask in masks() {
        let ready = || {
            let mut s = session_with(mask);
            s.set_free_color(Well::Glyph, free_fg);
            s.set_free_color(Well::Background, free_bg);
            s
        };
        for tool in [Tool::Pencil, Tool::Eraser, Tool::Fill] {
            let mut s = ready();
            s.set_tool(tool);
            let shown = s.painted_preview(tool, TARGET.0, TARGET.1, Reflection::Itself);
            click(&mut s, TARGET);
            let written = screen_look(&s, cell_at(&s, TARGET));
            assert_eq!(shown, Some(written), "{tool:?} under {mask:?}");
        }
        for tool in [Tool::Line, Tool::Rect, Tool::Ellipse] {
            for filled in [false, true] {
                let mut s = ready();
                s.filled = filled;
                s.set_tool(tool);
                s.pointer_down(TARGET.0, TARGET.1);
                s.pointer_drag(TARGET.0 + 2, TARGET.1 + 1);
                let shown = s.painted_preview(tool, TARGET.0, TARGET.1, Reflection::Itself);
                s.pointer_up(TARGET.0 + 2, TARGET.1 + 1);
                let written = screen_look(&s, cell_at(&s, TARGET));
                assert_eq!(
                    shown,
                    Some(written),
                    "{tool:?} filled={filled} under {mask:?}"
                );
            }
        }
    }
}

#[test]
fn the_preview_has_nothing_for_other_tools_or_outside_the_canvas() {
    let s = session();
    for tool in [Tool::Picker, Tool::Select, Tool::Text] {
        assert_eq!(
            s.painted_preview(tool, TARGET.0, TARGET.1, Reflection::Itself),
            None
        );
    }
    for (x, y) in [(-1, 0), (0, -1), (6, 0), (0, 4)] {
        assert_eq!(
            s.painted_preview(Tool::Pencil, x, y, Reflection::Itself),
            None
        );
    }
}

#[test]
fn a_free_color_joins_the_palette_only_when_written() {
    let free_fg = Rgb::new(3, 251, 17);
    let free_bg = Rgb::new(9, 8, 250);
    let colors = |s: &Session| s.doc().palette.len();
    let glyph_only = Mask::new(true, false, false).unwrap();
    let color_only = Mask::new(false, true, false).unwrap();
    let no_background = Mask::new(true, true, false).unwrap();

    // Glyph alone over a cell that has a glyph keeps its color: nothing joins.
    let mut s = session_with(glyph_only);
    s.set_free_color(Well::Glyph, free_fg);
    let before = colors(&s);
    click(&mut s, TARGET);
    assert_eq!(colors(&s), before);
    assert_eq!(
        cell_at(&s, TARGET),
        Cell {
            ink: Some(Ink {
                glyph: HASH,
                fg: ColorId(1)
            }),
            bg: Some(ColorId(2)),
        }
    );
    assert_eq!(s.brush_rgb(Well::Glyph), Some(free_fg), "still pending");

    // Glyph alone over an empty cell takes the brush color: it joins.
    let mut s = session_with(glyph_only);
    s.set_free_color(Well::Glyph, free_fg);
    let before = colors(&s);
    click(&mut s, (0, 0));
    assert_eq!(colors(&s), before + 1);
    let written = cell_at(&s, (0, 0));
    assert_eq!(
        s.doc().palette.get(written.ink.unwrap().fg),
        Some(free_fg),
        "the new entry holds the free color"
    );

    // Color alone over an empty cell writes nothing: nothing joins, nothing changes.
    let mut s = session_with(color_only);
    s.set_free_color(Well::Glyph, free_fg);
    let (before, revision) = (colors(&s), s.revision());
    click(&mut s, (0, 0));
    assert_eq!(colors(&s), before);
    assert_eq!(s.revision(), revision);
    assert_eq!(s.brush_rgb(Well::Glyph), Some(free_fg), "still pending");

    // A free background with Background off is not written either.
    let mut s = session_with(no_background);
    s.set_free_color(Well::Background, free_bg);
    let before = colors(&s);
    click(&mut s, TARGET);
    assert_eq!(colors(&s), before);
    assert_eq!(
        s.brush_rgb(Well::Background),
        Some(free_bg),
        "still pending"
    );
}

#[test]
fn color_alone_erases_nothing_and_says_so() {
    let color_only = Mask::new(false, true, false).unwrap();
    let mut s = session_with(color_only);
    assert!(!s.erased_nothing());
    s.set_tool(Tool::Eraser);
    let revision = s.revision();
    click(&mut s, TARGET);
    assert_eq!(cell_at(&s, TARGET), original());
    assert_eq!(s.revision(), revision);
    assert!(!s.can_undo());
    assert!(s.erased_nothing());

    assert!(s.toggle_channel(Channel::Glyph));
    assert!(!s.erased_nothing());

    assert!(s.toggle_channel(Channel::Glyph));
    assert_eq!(s.mask(), color_only);
    click(&mut s, TARGET);
    assert!(s.erased_nothing());
    s.set_tool(Tool::Pencil);
    s.pointer_down(0, 0);
    s.pointer_up(0, 0);
    assert!(!s.erased_nothing(), "another press clears it");

    s.set_tool(Tool::Text);
    click(&mut s, (3, 1));
    s.text_backspace();
    assert!(s.erased_nothing(), "a backspace follows the eraser rule");
    s.type_char('#');
    assert!(!s.erased_nothing(), "a keystroke clears it");
}

/// A session with two layers and two frames, Color alone on, a recolor already done (one undo
/// step) and the eraser just refused on the target: the notice is up.
fn refused() -> Session {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(HASH, Some('#'), vec![true]).unwrap();
    font.insert(LETTER, Some('A'), vec![true]).unwrap();
    let mut doc = Document::new(6, 4, font).unwrap();
    doc.cel_mut(0, 0)
        .unwrap()
        .set(TARGET.0, TARGET.1, original());
    doc.add_layer("Top");
    doc.add_frame(100);
    let mut s = Session::new(doc);
    s.brush = brush();
    for channel in [Channel::Glyph, Channel::Background] {
        assert!(s.toggle_channel(channel));
    }
    click(&mut s, TARGET);
    assert!(s.can_undo(), "the recolor is a step");
    s.set_tool(Tool::Eraser);
    click(&mut s, TARGET);
    assert!(s.erased_nothing());
    s
}

#[test]
fn the_notice_stays_after_a_refused_press_and_a_refused_backspace() {
    let mut s = refused();
    assert!(s.erased_nothing(), "right after the refused press");
    s.set_tool(Tool::Text);
    click(&mut s, (3, 1));
    s.text_backspace();
    assert!(s.erased_nothing(), "right after the refused backspace");
}

#[test]
fn the_notice_ends_with_an_undo_and_with_a_redo() {
    let mut s = refused();
    s.undo();
    assert!(!s.erased_nothing(), "undo");
    s.set_tool(Tool::Pencil);
    s.set_tool(Tool::Eraser);
    click(&mut s, TARGET);
    assert!(s.erased_nothing());
    assert!(s.can_redo());
    s.redo();
    assert!(!s.erased_nothing(), "redo");
}

#[test]
fn the_notice_ends_with_a_change_of_layer_frame_or_tool() {
    let mut s = refused();
    assert!(s.set_layer(1));
    assert!(!s.erased_nothing(), "layer");
    assert!(s.set_layer(0));
    assert!(
        !s.erased_nothing(),
        "back on the layer, the notice stays gone"
    );

    let mut s = refused();
    assert!(s.set_frame(1));
    assert!(!s.erased_nothing(), "frame");

    let mut s = refused();
    s.set_tool(Tool::Pencil);
    assert!(!s.erased_nothing(), "tool");
    s.set_tool(Tool::Eraser);
    assert!(
        !s.erased_nothing(),
        "back on the eraser, the notice stays gone"
    );

    let mut s = refused();
    assert!(s.set_right_tool(Tool::Pencil));
    assert!(!s.erased_nothing(), "right tool");

    let mut s = refused();
    s.set_tool(Tool::Text);
    assert!(!s.erased_nothing(), "the text tool, before any backspace");
}

#[test]
fn a_dragged_eraser_stroke_under_color_alone_also_says_so() {
    let mut s = session_with(Mask::new(false, true, false).unwrap());
    s.set_tool(Tool::Eraser);
    s.pointer_down(0, 1);
    s.pointer_drag(4, 1);
    assert_eq!(s.gesture_tool(), Some(Tool::Eraser));
    s.pointer_up(4, 1);
    assert_eq!(s.gesture_tool(), None);
    assert_eq!(cell_at(&s, TARGET), original());
    assert!(s.erased_nothing());
}

#[test]
fn typing_with_color_alone_recolors_and_advances() {
    let mut s = session_with(Mask::new(false, true, false).unwrap());
    s.set_tool(Tool::Text);
    click(&mut s, TARGET);
    s.type_char('#');
    assert_eq!(
        cell_at(&s, TARGET),
        Cell {
            ink: Some(Ink {
                glyph: LETTER,
                fg: ColorId(4)
            }),
            bg: Some(ColorId(2)),
        }
    );
    let cursor = s.text_cursor().unwrap();
    assert_eq!((cursor.x, cursor.y), (3, 1));

    s.type_char('#');
    assert_eq!(cell_at(&s, (3, 1)), Cell::EMPTY);
    let cursor = s.text_cursor().unwrap();
    assert_eq!((cursor.x, cursor.y), (4, 1));
}

#[test]
fn pasting_text_with_color_alone_follows_the_same_rule_in_one_step() {
    let mut s = session_with(Mask::new(false, true, false).unwrap());
    s.set_tool(Tool::Text);
    click(&mut s, TARGET);
    s.paste_text("##");
    assert_eq!(cell_at(&s, TARGET).ink.unwrap().fg, ColorId(4));
    assert_eq!(cell_at(&s, (3, 1)), Cell::EMPTY);
    let cursor = s.text_cursor().unwrap();
    assert_eq!((cursor.x, cursor.y), (4, 1));
    s.undo();
    assert_eq!(cell_at(&s, TARGET), original());
    assert!(!s.can_undo());
}

#[test]
fn the_last_channel_stays_on() {
    assert_eq!(session().mask(), Mask::ALL);
    let mut s = session();
    assert!(s.toggle_channel(Channel::Glyph));
    assert!(s.toggle_channel(Channel::Color));
    assert!(!s.toggle_channel(Channel::Background));
    assert!(s.mask().has(Channel::Background));
    assert!(!s.mask().has(Channel::Glyph));
    assert!(!s.mask().has(Channel::Color));
}

/// The left-right axis in the middle of the 6-column drawing: `TARGET` reflects onto (3, 1).
const MIDDLE: Mirror = Mirror {
    vertical: Some(6),
    horizontal: None,
};

/// Where `TARGET` reflects.
const REFLECTED: (i32, i32) = (3, 1);

#[test]
fn reflections_write_through_the_mask() {
    for mask in masks() {
        let painted = Cell::from(mask.paint(Look::from(original()), brush()));
        let erased = Cell::from(mask.erase(Look::from(original())));
        let mirrored = || {
            let mut s = session_with(mask);
            assert!(s.set_mirror(MIDDLE));
            let mut doc = s.doc().clone();
            doc.cel_mut(0, 0)
                .unwrap()
                .set(REFLECTED.0, REFLECTED.1, original());
            let mut s = Session::new(doc);
            s.brush = brush();
            for channel in [Channel::Glyph, Channel::Color, Channel::Background] {
                if !mask.has(channel) {
                    assert!(s.toggle_channel(channel));
                }
            }
            s
        };
        for tool in [
            Tool::Pencil,
            Tool::Line,
            Tool::Rect,
            Tool::Ellipse,
            Tool::Fill,
        ] {
            let mut s = mirrored();
            s.set_tool(tool);
            click(&mut s, TARGET);
            assert_eq!(cell_at(&s, REFLECTED), painted, "{tool:?} under {mask:?}");
        }
        let mut s = mirrored();
        s.set_tool(Tool::Eraser);
        click(&mut s, TARGET);
        assert_eq!(cell_at(&s, REFLECTED), erased, "Eraser under {mask:?}");
    }
}

#[test]
fn the_preview_shows_what_will_be_written_with_the_mirror() {
    let free_fg = Rgb::new(3, 251, 17);
    let free_bg = Rgb::new(9, 8, 250);
    for mask in masks() {
        let ready = || {
            let mut s = session_with(mask);
            assert!(s.set_mirror(MIDDLE));
            s.set_free_color(Well::Glyph, free_fg);
            s.set_free_color(Well::Background, free_bg);
            s
        };
        for tool in [Tool::Pencil, Tool::Eraser, Tool::Fill] {
            let mut s = ready();
            s.set_tool(tool);
            let copies = s.hover_copies(TARGET);
            assert_eq!(copies.len(), 2);
            let shown: Vec<_> = copies
                .iter()
                .map(|&((x, y), r)| s.painted_preview(tool, x, y, r))
                .collect();
            click(&mut s, TARGET);
            let written: Vec<_> = copies
                .iter()
                .map(|&(at, _)| Some(screen_look(&s, cell_at(&s, at))))
                .collect();
            assert_eq!(shown, written, "{tool:?} under {mask:?}");
        }
        for tool in [Tool::Line, Tool::Rect, Tool::Ellipse] {
            for filled in [false, true] {
                let mut s = ready();
                s.filled = filled;
                s.set_tool(tool);
                s.pointer_down(TARGET.0, TARGET.1);
                s.pointer_drag(TARGET.0 + 2, TARGET.1 + 1);
                let copies = s.preview();
                assert!(copies.iter().any(|&(_, r)| r == Reflection::LeftRight));
                let shown: Vec<_> = copies
                    .iter()
                    .map(|&((x, y), r)| s.painted_preview(tool, x, y, r))
                    .collect();
                s.pointer_up(TARGET.0 + 2, TARGET.1 + 1);
                let written: Vec<_> = copies
                    .iter()
                    .map(|&(at, _)| Some(screen_look(&s, cell_at(&s, at))))
                    .collect();
                assert_eq!(shown, written, "{tool:?} filled={filled} under {mask:?}");
            }
        }
    }
}
