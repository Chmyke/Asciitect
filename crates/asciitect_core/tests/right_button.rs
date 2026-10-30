//! The right button has a tool of its own, and the first button pressed leads a gesture.

use asciitect_core::{
    BoxStyle, Brush, BrushTip, Button, Cell, Channel, ColorId, Document, FillMode, Font, GlyphId,
    GradientSettings, Ink, Mask, RectShape, Session, TextShape, Tool, ToolSettings,
};

const HASH: GlyphId = GlyphId(35);
const LETTER: GlyphId = GlyphId(65);

/// A 6 x 4 drawing of two frames, a `#` and `A` font, and the pencil in hand.
fn session() -> Session {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(HASH, Some('#'), vec![true]).unwrap();
    font.insert(LETTER, Some('A'), vec![true]).unwrap();
    let mut doc = Document::new(6, 4, font).unwrap();
    doc.add_frame(100);
    let mut session = Session::new(doc);
    session.brush = Brush {
        glyph: Some(HASH),
        fg: ColorId(1),
        bg: None,
    };
    session
}

/// The cell at (`x`, `y`) of the edited cel.
fn cell(session: &Session, x: i32, y: i32) -> Cell {
    session
        .doc()
        .cel(session.layer(), session.frame())
        .unwrap()
        .get(x, y)
        .unwrap()
}

/// Whether the cell at (`x`, `y`) holds nothing.
fn is_empty(session: &Session, x: i32, y: i32) -> bool {
    cell(session, x, y) == Cell::EMPTY
}

/// A left pencil stroke over `from..=to` of row `y`.
fn pencil_row(session: &mut Session, y: i32, from: i32, to: i32) {
    session.tool = Tool::Pencil;
    session.pointer_down(from, y);
    session.pointer_drag(to, y);
    session.pointer_up(to, y);
}

#[test]
fn the_right_tool_is_the_eraser_at_first_and_never_select_or_text() {
    let mut session = session();
    assert_eq!(session.right_tool(), Tool::Eraser);
    assert!(!session.set_right_tool(Tool::Select));
    assert!(!session.set_right_tool(Tool::Text));
    assert_eq!(session.right_tool(), Tool::Eraser);
    for tool in [
        Tool::Pencil,
        Tool::Line,
        Tool::Rect,
        Tool::Ellipse,
        Tool::Fill,
        Tool::Picker,
    ] {
        assert!(session.set_right_tool(tool));
        assert_eq!(session.right_tool(), tool);
    }
    assert!(!session.set_right_tool(Tool::Text));
    assert_eq!(session.right_tool(), Tool::Picker);
}

#[test]
fn a_right_gesture_uses_the_right_tool_with_the_same_brush_and_mask() {
    // The eraser.
    let mut session = session();
    pencil_row(&mut session, 0, 0, 4);
    let drawn = session.doc().clone();
    session.pointer_down_by(Button::Right, 1, 0);
    session.pointer_drag(3, 0);
    session.pointer_up_by(Button::Right, 3, 0);
    assert!(!is_empty(&session, 0, 0));
    for x in 1..=3 {
        assert!(is_empty(&session, x, 0), "cell {x} is erased");
    }
    assert!(!is_empty(&session, 4, 0));
    assert_eq!(session.tool, Tool::Pencil, "the left tool is untouched");
    session.undo();
    assert_eq!(
        session.doc(),
        &drawn,
        "one undo brings the three cells back"
    );

    // The fill, under the same mask as the pencil.
    let mut session = self::session();
    pencil_row(&mut session, 0, 0, 4);
    assert!(session.set_right_tool(Tool::Fill));
    assert!(session.toggle_channel(Channel::Background));
    assert!(session.toggle_channel(Channel::Glyph));
    session.brush.fg = ColorId(2);
    session.pointer_down_by(Button::Right, 2, 0);
    session.pointer_up_by(Button::Right, 2, 0);
    for x in 0..=4 {
        let ink = cell(&session, x, 0).ink.unwrap();
        assert_eq!((ink.glyph, ink.fg), (HASH, ColorId(2)), "cell {x}");
    }
    assert!(is_empty(&session, 5, 0));

    // The picker loads the brush.
    let mut font = Font::new(1, 1).unwrap();
    font.insert(HASH, Some('#'), vec![true]).unwrap();
    font.insert(LETTER, Some('A'), vec![true]).unwrap();
    let mut doc = Document::new(6, 4, font).unwrap();
    doc.cel_mut(0, 0).unwrap().set(
        3,
        2,
        Cell {
            ink: Some(Ink {
                glyph: LETTER,
                fg: ColorId(3),
            }),
            bg: Some(ColorId(2)),
        },
    );
    let mut session = Session::new(doc);
    assert!(session.set_right_tool(Tool::Picker));
    session.pointer_down_by(Button::Right, 3, 2);
    session.pointer_up_by(Button::Right, 3, 2);
    assert_eq!(
        session.brush,
        Brush {
            glyph: Some(LETTER),
            fg: ColorId(3),
            bg: Some(ColorId(2)),
        }
    );
}

#[test]
fn the_first_button_leads() {
    // The left button leads a line; the right button's press and release are ignored.
    let mut session = session();
    session.tool = Tool::Line;
    session.pointer_down(1, 1);
    session.pointer_drag(3, 1);
    session.pointer_down_by(Button::Right, 3, 1);
    session.pointer_up_by(Button::Right, 3, 1);
    assert_eq!(session.gesture_button(), Some(Button::Left));
    assert!((1..=5).all(|x| is_empty(&session, x, 1)));
    session.pointer_drag(5, 1);
    session.pointer_up(5, 1);
    assert_eq!(session.gesture_button(), None);
    assert!((1..=5).all(|x| !is_empty(&session, x, 1)));
    session.undo();
    assert!(
        (0..6).all(|x| is_empty(&session, x, 1)),
        "one undo removes the five cells"
    );

    // The right button leads a line; the left button's press and release are ignored.
    let mut session = self::session();
    assert!(session.set_right_tool(Tool::Line));
    session.pointer_down_by(Button::Right, 1, 1);
    session.pointer_drag(3, 1);
    session.pointer_down(3, 1);
    session.pointer_up(3, 1);
    assert_eq!(session.gesture_button(), Some(Button::Right));
    assert!((1..=5).all(|x| is_empty(&session, x, 1)));
    session.pointer_up_by(Button::Right, 5, 1);
    assert!((1..=5).all(|x| !is_empty(&session, x, 1)));
    session.undo();
    assert!((0..6).all(|x| is_empty(&session, x, 1)));
}

#[test]
fn a_lost_release_is_recovered_only_by_the_leading_button() {
    let mut session = session();
    session.pointer_down(0, 0);
    session.pointer_drag(2, 0);
    session.pointer_down_by(Button::Right, 5, 3);
    assert!(is_empty(&session, 5, 3));
    assert_eq!(session.gesture_button(), Some(Button::Left));

    session.pointer_down(4, 3);
    session.pointer_up(4, 3);
    assert!(!is_empty(&session, 4, 3));
    session.undo();
    assert!(is_empty(&session, 4, 3), "the new stroke is undone alone");
    assert!(
        (0..=2).all(|x| !is_empty(&session, x, 0)),
        "the old stroke stays"
    );
}

#[test]
fn a_right_click_does_nothing_while_a_paste_floats_or_a_selection_is_dragged() {
    // A floating paste.
    let mut session = session();
    pencil_row(&mut session, 0, 0, 1);
    session.tool = Tool::Select;
    session.pointer_down(0, 0);
    session.pointer_up(1, 0);
    session.copy();
    session.paste(2, 1);
    assert!(session.has_floating_selection());
    let before = session.doc().clone();
    let revision = session.revision();
    session.pointer_down_by(Button::Right, 0, 0);
    session.pointer_up_by(Button::Right, 0, 0);
    assert_eq!(session.doc(), &before);
    assert!(session.has_floating_selection(), "the paste still floats");
    assert_eq!(session.revision(), revision);
    assert_eq!(session.gesture_button(), None);

    // A selection being dragged out.
    let mut session = self::session();
    pencil_row(&mut session, 0, 0, 1);
    session.tool = Tool::Select;
    session.pointer_down(0, 1);
    session.pointer_drag(1, 2);
    session.pointer_down_by(Button::Right, 0, 0);
    session.pointer_up_by(Button::Right, 0, 0);
    assert_eq!(session.gesture_button(), Some(Button::Left));
    assert!(!is_empty(&session, 0, 0), "the right click erased nothing");
    session.pointer_up(2, 2);
    assert!(session.selection().is_some(), "the selection ends normally");
    assert!(!is_empty(&session, 0, 0));
}

#[test]
fn a_right_click_ends_text_entry_then_erases() {
    let mut session = session();
    session.set_tool(Tool::Text);
    session.pointer_down(1, 1);
    session.pointer_up(1, 1);
    session.type_char('A');
    assert!(session.accepts_text());
    assert!(!is_empty(&session, 1, 1));

    session.pointer_down_by(Button::Right, 1, 1);
    session.pointer_up_by(Button::Right, 1, 1);
    assert_eq!(session.text_cursor(), None);
    assert!(!session.accepts_text());
    assert!(is_empty(&session, 1, 1));
}

#[test]
fn tool_settings_carry_over_and_stay_valid() {
    let mut from = session();
    assert!(from.set_right_tool(Tool::Fill));
    assert!(from.toggle_channel(Channel::Glyph));
    assert!(from.toggle_channel(Channel::Background));
    from.filled = true;
    from.fill = FillMode {
        everywhere: true,
        all_frames: false,
    };
    let settings = from.tool_settings();
    assert_eq!(
        settings,
        ToolSettings {
            right_tool: Tool::Fill,
            mask: Mask::new(false, true, false).unwrap(),
            fill: FillMode {
                everywhere: true,
                all_frames: false,
            },
            filled: true,
            pencil_tip: BrushTip::default(),
            eraser_tip: BrushTip::default(),
            thickness: 1,
            rect_shape: RectShape::Plain,
            box_style: BoxStyle::Single,
            gradient: GradientSettings::default(),
            text_shape: TextShape::Cells,
            pixel_ink: None,
        }
    );

    let mut to = session();
    to.adopt_tool_settings(settings.clone());
    assert_eq!(to.tool_settings(), settings);
    assert_eq!(to.right_tool(), Tool::Fill);
    assert_eq!(to.mask(), settings.mask);
    assert_eq!(to.fill, settings.fill);
    assert!(to.filled);

    let mut kept = session();
    assert!(kept.set_right_tool(Tool::Line));
    kept.adopt_tool_settings(ToolSettings {
        right_tool: Tool::Text,
        ..settings
    });
    assert_eq!(
        kept.right_tool(),
        Tool::Line,
        "Text is refused, the target's tool stays"
    );
    assert_eq!(kept.mask(), settings.mask);
}

#[test]
fn the_gesture_tool_is_the_one_that_leads() {
    let mut session = session();
    assert_eq!(session.gesture_tool(), None);
    session.pointer_down_by(Button::Right, 1, 1);
    assert_eq!(session.gesture_tool(), Some(Tool::Eraser));
    assert_eq!(session.gesture_button(), Some(Button::Right));
    session.pointer_up_by(Button::Right, 1, 1);
    assert_eq!(session.gesture_tool(), None);
    session.pointer_down(1, 1);
    assert_eq!(session.gesture_tool(), Some(Tool::Pencil));
    session.pointer_up(1, 1);
    assert_eq!(session.gesture_tool(), None);
}
