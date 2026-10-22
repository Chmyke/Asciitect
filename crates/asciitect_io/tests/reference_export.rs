//! The reference picture is for tracing over on the screen: nothing a drawing is exported to
//! shows it, and nothing it is rendered to either.

use asciitect_core::{
    Cell, CellShape, ColorId, Document, Font, GlyphId, Ink, Palette, Placement, Reference, Rgb,
    Session,
};
use asciitect_io::{
    GifOptions, export_gif, export_png, export_text, picture_from_rgba, read_project, write_project,
};
use asciitect_render::render_frame;

/// Two frames of a few cells, in a 2 by 4 pixel font.
fn drawing() -> Document {
    let mut font = Font::new(2, 4).unwrap();
    font.insert(GlyphId(65), Some('A'), vec![true; 8]).unwrap();
    let mut doc = Document::new(3, 2, font).unwrap();
    doc.palette = Palette::from_colors(vec![Rgb::new(255, 0, 0), Rgb::new(0, 0, 255)]);
    doc.add_frame(125);
    for (frame, x, color) in [(0, 0, 0), (1, 2, 1)] {
        let cell = Cell {
            ink: Some(Ink {
                glyph: GlyphId(65),
                fg: ColorId(color),
            }),
            bg: Some(ColorId(1 - color)),
        };
        doc.cel_mut(0, frame).unwrap().set(x, 1, cell);
    }
    doc
}

/// The same drawing laid over a picture of loud, partly clear pixels, shown and fully opaque.
fn with_reference(doc: &Document) -> Document {
    let rgba: Vec<u8> = (0..16 * 16 * 4).map(|n| (n * 37 % 251) as u8).collect();
    let picture = picture_from_rgba(16, 16, rgba).unwrap();
    let placement = Placement {
        x: -3,
        y: 2,
        width: 40,
        opacity: 100,
        visible: true,
    };
    let reference = Reference { picture, placement };
    doc.clone().with_reference(Some(reference)).unwrap()
}

#[test]
fn a_reference_never_reaches_an_export() {
    let plain = drawing();
    for shape in [CellShape::Native, CellShape::Square] {
        let mut session = Session::new(plain.clone());
        assert!(shape == CellShape::Native || session.set_cell_shape(shape));
        let plain = session.doc().clone();
        let traced = with_reference(&plain);
        assert!(traced.reference().is_some() && plain.reference().is_none());

        for frame in 0..2 {
            for scale in [1, 3] {
                assert_eq!(
                    export_png(&traced, frame, scale).unwrap(),
                    export_png(&plain, frame, scale).unwrap(),
                    "PNG of frame {frame} at scale {scale}, {shape:?}"
                );
            }
            assert_eq!(
                export_text(&traced, frame).unwrap(),
                export_text(&plain, frame).unwrap(),
                "text of frame {frame}, {shape:?}"
            );
            assert_eq!(
                render_frame(&traced, frame, 2).unwrap(),
                render_frame(&plain, frame, 2).unwrap(),
                "render of frame {frame}, {shape:?}"
            );
        }
        let options = GifOptions {
            scale: 2,
            looping: true,
        };
        assert_eq!(
            export_gif(&traced, options).unwrap().bytes,
            export_gif(&plain, options).unwrap().bytes,
            "GIF, {shape:?}"
        );
    }
}

#[test]
fn a_hidden_reference_is_as_absent_from_an_export_as_a_shown_one() {
    let mut traced = with_reference(&drawing());
    let mut reference = traced.reference().unwrap().clone();
    reference.placement.visible = false;
    traced = traced.with_reference(Some(reference)).unwrap();
    assert_eq!(
        export_png(&traced, 0, 2).unwrap(),
        export_png(&drawing(), 0, 2).unwrap()
    );
}

#[test]
fn a_reference_is_in_the_project_file_and_in_nothing_that_is_exported() {
    let traced = with_reference(&drawing());
    let text = write_project(&traced);
    assert!(text.starts_with("asciitect 4\n"), "{}", &text[..40]);
    assert_eq!(read_project(&text).unwrap(), traced);
    // Taking the reference out gives back the file the drawing had without it.
    let without = traced.with_reference(None).unwrap();
    assert_eq!(write_project(&without), write_project(&drawing()));
}
