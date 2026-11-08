//! Pixel-exact reference image. Regenerate with ASCIITECT_BLESS=1 (exactly "1") after an
//! intended rendering change, then look at the image before committing it.

use std::path::Path;

use asciitect_core::{
    Cell, ColorId, Document, Font, Op, Palette, Rgb, Session, TimelineEdit, Tool,
};
use asciitect_io::{GifOptions, default_font, export_gif, export_png, read_project, write_project};

#[allow(dead_code)]
mod support;

/// A blue band on the bottom layer, yellow text on the top layer.
fn sample() -> Document {
    let mut doc = Document::new(8, 3, default_font()).unwrap();
    // The reference image predates the default palette: pin the colors it was made with.
    doc.palette = Palette::vga_16();
    doc.add_layer("Text");
    let mut session = Session::new(doc);

    session.tool = Tool::Rect;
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

/// Four different images lasting 20, 30, 100 and 1 230 ms: multiples of 10 ms of at least 20,
/// which a GIF holds exactly.
fn exact_timing() -> Document {
    let mut doc = Document::new(2, 1, Font::new(1, 1).unwrap()).unwrap();
    doc.palette = Palette::from_colors(vec![Rgb::new(255, 0, 0), Rgb::new(0, 0, 255)]);
    let edit = TimelineEdit::Duration { index: 0, ms: 20 };
    asciitect_core::apply(&mut doc, &Op::Timeline(edit)).unwrap();
    for ms in [30, 100, 1230] {
        doc.add_frame(ms);
    }
    for frame in 0..4 {
        let bg = Some(ColorId(frame as u32 % 2));
        let x = frame as i32 / 2;
        doc.cel_mut(0, frame)
            .unwrap()
            .set(x, 0, Cell { ink: None, bg });
    }
    doc
}

#[test]
fn exact_timing_matches_the_reference_gif_byte_for_byte() {
    let options = GifOptions {
        scale: 1,
        looping: true,
    };
    let exported = export_gif(&exact_timing(), options).unwrap();
    assert!(!exported.timing_adjusted);
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/exact_timing.gif");
    if std::env::var("ASCIITECT_BLESS").is_ok_and(|value| value == "1") {
        std::fs::write(&path, &exported.bytes).unwrap();
    }
    let reference =
        std::fs::read(&path).expect("no reference GIF: run once with ASCIITECT_BLESS=1");
    assert!(
        exported.bytes == reference,
        "GIF differs from tests/golden/exact_timing.gif"
    );
}

/// 8 x 4 cells, two layers, four images: layer 0 shares one drawing over images 0 to 2.
#[test]
fn block_file_opens_and_exports_like_its_dense_twin() {
    let (block, dense) = support::blocks::block_and_dense();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/block.asciitect");
    if std::env::var("ASCIITECT_BLESS").is_ok_and(|value| value == "1") {
        std::fs::write(&path, write_project(&block)).unwrap();
    }
    let text =
        std::fs::read_to_string(&path).expect("no reference file: run once with ASCIITECT_BLESS=1");
    assert!(text.starts_with("asciitect 5\n"));
    assert_eq!(text.matches("\nsame ").count(), 2);
    let opened = read_project(&text).unwrap();
    assert!(!opened.is_dense());
    assert_eq!(opened, block);
    assert_eq!(write_project(&opened), text);
    for frame in 0..4 {
        let from_file = export_png(&opened, frame, 2).unwrap();
        let from_copies = export_png(&dense, frame, 2).unwrap();
        assert!(from_file == from_copies, "image {frame}");
    }
}

/// A block of twelve images that slides six cells and turns a quarter: its file and its GIF.
#[test]
fn motion_file_and_gif_match_their_references() {
    let doc = support::motion::sliding_block();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    let (file, gif) = (dir.join("motion.asciitect"), dir.join("motion.gif"));
    let exported = export_gif(
        &doc,
        GifOptions {
            scale: 4,
            looping: true,
        },
    )
    .unwrap();
    if std::env::var("ASCIITECT_BLESS").is_ok_and(|value| value == "1") {
        std::fs::write(&file, write_project(&doc)).unwrap();
        std::fs::write(&gif, &exported.bytes).unwrap();
    }
    let text =
        std::fs::read_to_string(&file).expect("no reference file: run once with ASCIITECT_BLESS=1");
    assert!(text.starts_with("asciitect 5\n"));
    assert_eq!(text.matches("\nkey ").count(), 4);
    let opened = read_project(&text).unwrap();
    assert_eq!(opened, doc);
    assert_eq!(write_project(&opened), text);
    let reference = std::fs::read(&gif).expect("no reference GIF: run once with ASCIITECT_BLESS=1");
    assert!(
        exported.bytes == reference,
        "GIF differs from tests/golden/motion.gif"
    );
    // The file opened later draws the same animation as the document it was written from.
    let reopened = export_gif(
        &opened,
        GifOptions {
            scale: 4,
            looping: true,
        },
    )
    .unwrap();
    assert!(reopened.bytes == reference);
}
