//! Pixel-exact reference image. Regenerate with ASCIITECT_BLESS=1 (exactly "1") after an
//! intended rendering change, then look at the image before committing it.

use std::path::Path;

use asciitect_core::{ColorId, Document, Palette, Session, Tool};
use asciitect_io::{default_font, export_png};

/// A blue band on the bottom layer, yellow text on the top layer.
fn sample() -> Document {
    let mut doc = Document::new(8, 3, default_font()).unwrap();
    // The reference image predates the default palette: pin the colors it was made with.
    doc.palette = Palette::vga_16();
    doc.add_layer("Text");
    let mut session = Session::new(doc);

    session.tool = Tool::Line;
    session.brush.glyph = None;
    session.brush.bg = Some(ColorId(1));
    session.pointer_down(0, 1);
    session.pointer_drag(7, 1);
    session.pointer_up(7, 1);

    assert!(session.set_layer(1));
    session.brush.fg = ColorId(14);
    session.brush.bg = None;
    session.tool = Tool::Text;
    session.pointer_down(1, 1);
    session.pointer_up(1, 1);
    for ch in "ASCII!".chars() {
        session.type_char(ch);
    }
    session.into_document()
}

fn decode(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .unwrap();
    let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut rgba).unwrap();
    rgba.truncate(info.buffer_size());
    (info.width, info.height, rgba)
}

#[test]
fn sample_matches_the_reference_image() {
    let rendered = export_png(&sample(), 0, 4).unwrap();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/sample.png");
    if std::env::var("ASCIITECT_BLESS").is_ok_and(|value| value == "1") {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &rendered).unwrap();
    }
    let reference =
        std::fs::read(&path).expect("no reference image: run once with ASCIITECT_BLESS=1");
    assert_eq!(decode(&rendered).0, 256);
    assert_eq!(decode(&rendered).1, 96);
    assert!(
        decode(&rendered) == decode(&reference),
        "rendering differs from tests/golden/sample.png"
    );
}
