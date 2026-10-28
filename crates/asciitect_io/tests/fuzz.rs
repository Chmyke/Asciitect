//! Damaged files, made from valid ones by a fixed-seed generator: every reader answers with
//! an error or a value, never a panic, and every value read is written back unchanged.

use std::borrow::Cow;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use asciitect_core::{
    Cell, ColorId, Document, DocumentParts, Font, GlyphId, Ink, Palette, Placement, Reference, Rgb,
    Tag,
};
use asciitect_io::{
    GifOptions, GifPlayback, MAX_ANIMATION_FRAMES, MAX_PICTURE_PIXELS, MAX_PICTURE_SIDE,
    decode_animation, export_gif, import_picture, picture_from_rgba, read_font_file, read_project,
    write_font_file, write_project,
};

#[allow(dead_code)]
mod support;

/// Xorshift: the same seed gives the same cases everywhere.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }
}

/// Characters and words that sit at the edges of the grammar.
const PIECES: &[&str] = &[
    "\n", "\r", "\r\n", " ", "\t", ":", "-", ".", "#", "0", "9", "\u{feff}", "é", "\0", "U+",
];
const WORDS: &[&str] = &[
    "0",
    "1",
    "-1",
    "+1",
    "64",
    "65",
    "1024",
    "1025",
    "4294967295",
    "4294967296",
    "18446744073709551616",
    "U+D800",
    "U+110000",
    "U+0",
    "-:-:-",
    "999:0:0",
    "0:999:0",
    "",
    "layer",
    "value",
    "key",
    "position",
    "rotation",
    "linear",
    "hold",
    "36000",
    "36001",
    "cel",
    "glyph",
];

/// One to three random edits: a character inserted or removed, a word replaced, a line
/// removed, repeated or swapped with another.
fn damage(text: &str, rng: &mut Rng) -> String {
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    for _ in 0..1 + rng.below(3) {
        let line = rng.below(lines.len());
        match rng.below(6) {
            0 => {
                let chars: Vec<char> = lines[line].chars().collect();
                let at = rng.below(chars.len() + 1);
                let mut edited: String = chars[..at].iter().collect();
                edited.push_str(rng.pick(PIECES));
                edited.extend(&chars[at..]);
                lines[line] = edited;
            }
            1 => {
                let mut chars: Vec<char> = lines[line].chars().collect();
                if !chars.is_empty() {
                    chars.remove(rng.below(chars.len()));
                }
                lines[line] = chars.into_iter().collect();
            }
            2 => {
                let mut words: Vec<&str> = lines[line].split(' ').collect();
                let at = rng.below(words.len());
                words[at] = rng.pick(WORDS);
                lines[line] = words.join(" ");
            }
            3 => {
                lines.remove(line);
                if lines.is_empty() {
                    lines.push(String::new());
                }
            }
            4 => {
                let copy = lines[line].clone();
                lines.insert(line, copy);
            }
            _ => {
                let other = rng.below(lines.len());
                lines.swap(line, other);
            }
        }
    }
    lines.join("\n")
}

/// Every prefix of `text` cut at a character boundary, then `cases` damaged copies.
fn inputs(text: &str, seed: u64, cases: usize) -> Vec<String> {
    let mut all: Vec<String> = text
        .char_indices()
        .map(|(at, _)| text[..at].to_owned())
        .collect();
    let mut rng = Rng(seed);
    all.extend((0..cases).map(|_| damage(text, &mut rng)));
    all
}

/// Runs `read` on `input`, turning a panic into a failure that shows the input.
fn survives<T>(input: &str, read: impl FnOnce(&str) -> T) -> T {
    match catch_unwind(AssertUnwindSafe(|| read(input))) {
        Ok(value) => value,
        Err(_) => panic!("the reader panicked on {input:?}"),
    }
}

fn font() -> Font {
    let mut font = Font::new(2, 3).unwrap();
    font.insert(GlyphId(32), Some(' '), vec![false; 6]).unwrap();
    font.insert(GlyphId(35), Some('#'), vec![true; 6]).unwrap();
    font.insert(
        GlyphId(233),
        Some('é'),
        vec![true, false, false, true, true, false],
    )
    .unwrap();
    font.insert(
        GlyphId(7000),
        None,
        vec![false, true, false, true, false, true],
    )
    .unwrap();
    font
}

/// Three layers, one hidden and locked, three frames, tags and every kind of cell.
fn drawing() -> Document {
    let mut doc = Document::new(4, 2, font()).unwrap();
    doc.palette = Palette::from_colors(vec![
        Rgb::new(0, 0, 0),
        Rgb::new(255, 255, 255),
        Rgb::new(12, 200, 7),
    ]);
    doc.add_layer("  odd: name ");
    doc.add_layer("");
    doc.add_frame(0);
    doc.add_frame(4_000_000);
    let top = doc.layer_mut(2).unwrap();
    top.visible = false;
    top.locked = true;
    doc.tags.push(Tag {
        name: "walk cycle".to_owned(),
        from: 0,
        to: 2,
    });
    let glyphs = [GlyphId(32), GlyphId(35), GlyphId(233), GlyphId(7000)];
    let mut n = 0usize;
    for frame in 0..3 {
        for layer in 0..3 {
            for x in 0..4 {
                n += 1;
                let ink = (!n.is_multiple_of(3)).then(|| Ink {
                    glyph: glyphs[n % 4],
                    fg: ColorId((n % 3) as u32),
                });
                let bg = (n % 4 != 1).then(|| ColorId((n % 2) as u32 * 2));
                doc.cel_mut(layer, frame)
                    .unwrap()
                    .set(x, (n % 2) as i32, Cell { ink, bg });
            }
        }
    }
    doc
}

#[test]
fn damaged_projects_are_refused_or_read_back_unchanged() {
    let text = write_project(&drawing());
    assert_eq!(read_project(&text), Ok(drawing()));
    for input in inputs(&text, 0x5eed_0001, 20000) {
        if let Ok(doc) = survives(&input, read_project) {
            assert_eq!(read_project(&write_project(&doc)), Ok(doc), "{input:?}");
        }
    }
}

#[test]
fn damaged_projects_with_a_reference_are_refused_or_read_back_unchanged() {
    // A picture of 7 by 5 pixels: a PNG of a few dozen bytes, a base64 line or two.
    let rgba: Vec<u8> = (0..7 * 5 * 4).map(|n| (n * 53 % 256) as u8).collect();
    let reference = Reference {
        picture: picture_from_rgba(7, 5, rgba).unwrap(),
        placement: Placement {
            x: -2,
            y: 9,
            width: 14,
            opacity: 40,
            visible: true,
        },
    };
    let doc = drawing().with_reference(Some(reference)).unwrap();
    let text = write_project(&doc);
    assert!(text.starts_with("asciitect 4\n"));
    assert_eq!(read_project(&text), Ok(doc));
    for input in inputs(&text, 0x5eed_0004, 20000) {
        if let Ok(doc) = survives(&input, read_project) {
            assert_eq!(read_project(&write_project(&doc)), Ok(doc), "{input:?}");
        }
    }
}

/// `drawing()` with its middle layer showing one drawing through all three frames, and its
/// top layer one through the last two: the file is format 5, with `same` lines.
fn blocks() -> Document {
    let doc = drawing();
    let mut grids = Vec::new();
    let mut slots = Vec::new();
    for frame in 0..3 {
        for layer in 0..3 {
            let shared = (layer == 1 && frame > 0) || (layer == 2 && frame == 2);
            if shared {
                slots.push(slots[(frame - 1) * 3 + layer]);
            } else {
                slots.push(grids.len() as u32);
                grids.push(doc.cel(layer, frame).unwrap().clone());
            }
        }
    }
    Document::from_parts(DocumentParts {
        cols: doc.cols(),
        rows: doc.rows(),
        palette: doc.palette.clone(),
        font: doc.font.clone(),
        cell_shape: doc.cell_shape(),
        mirror: doc.mirror(),
        layers: doc.layers().to_vec(),
        frames: doc.frames().to_vec(),
        cels: grids,
        slots: Some(slots),
        tags: doc.tags.clone(),
    })
    .unwrap()
}

#[test]
fn damaged_block_projects_are_refused_or_read_back_unchanged() {
    let doc = blocks();
    let text = write_project(&doc);
    assert!(text.starts_with("asciitect 5\n"));
    assert!(text.contains("same 1 1\n"), "{text}");
    assert_eq!(read_project(&text), Ok(doc));
    for input in inputs(&text, 0x5eed_0005, 20000) {
        if let Ok(doc) = survives(&input, read_project) {
            assert_eq!(read_project(&write_project(&doc)), Ok(doc), "{input:?}");
        }
    }
}

#[test]
fn damaged_motion_projects_are_refused_or_read_back_unchanged() {
    let doc = support::motion::sliding_block();
    let text = write_project(&doc);
    assert!(text.contains(
        "
key position 11 6 0 linear
"
    ));
    assert_eq!(read_project(&text), Ok(doc));
    for input in inputs(&text, 0x5eed_0006, 20000) {
        if let Ok(doc) = survives(&input, read_project) {
            assert_eq!(read_project(&write_project(&doc)), Ok(doc), "{input:?}");
        }
    }
}

#[test]
fn damaged_font_files_are_refused_or_read_back_unchanged() {
    let text = write_font_file(&font());
    assert_eq!(read_font_file(&text), Ok(font()));
    for input in inputs(&text, 0x5eed_0002, 20000) {
        if let Ok(font) = survives(&input, read_font_file) {
            assert_eq!(
                read_font_file(&write_font_file(&font)),
                Ok(font),
                "{input:?}"
            );
        }
    }
}

#[test]
fn damaged_gifs_are_refused_or_played_without_panicking() {
    let options = GifOptions {
        scale: 2,
        looping: true,
    };
    let bytes = export_gif(&drawing(), options).unwrap().bytes;
    let play = |bytes: Vec<u8>| {
        let Ok(mut playback) = GifPlayback::new(Arc::from(bytes)) else {
            return;
        };
        // A looping animation never ends: a few passes are enough.
        for _ in 0..12 {
            if !matches!(playback.advance(), Ok(true)) {
                break;
            }
        }
    };
    let mut rng = Rng(0x5eed_0003);
    let mut cases: Vec<Vec<u8>> = (0..bytes.len()).map(|end| bytes[..end].to_vec()).collect();
    for _ in 0..2000 {
        let mut damaged = bytes.clone();
        for _ in 0..1 + rng.below(4) {
            let at = rng.below(damaged.len());
            damaged[at] ^= 1 << rng.below(8);
        }
        cases.push(damaged);
    }
    for case in cases {
        let shown = format!("{case:?}");
        if catch_unwind(AssertUnwindSafe(|| play(case))).is_err() {
            panic!("the decoder panicked on {shown}");
        }
    }
}

/// A PNG written by the encoder: `data` in the given color type and depth, with the palette and
/// the transparency of an indexed one.
fn small_png(
    (width, height): (u32, u32),
    color: png::ColorType,
    depth: png::BitDepth,
    palette: Option<(&[u8], &[u8])>,
    data: &[u8],
) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(color);
    encoder.set_depth(depth);
    if let Some((colors, alphas)) = palette {
        encoder.set_palette(colors.to_vec());
        encoder.set_trns(alphas.to_vec());
    }
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(data).unwrap();
    writer.finish().unwrap();
    out
}

/// A GIF of a 6 by 5 screen with a global palette and the given images (left, top, width,
/// height, interlaced), each with a transparent index, those at an odd column with a local palette.
fn small_gif(images: &[(u16, u16, u16, u16, bool)]) -> Vec<u8> {
    let global = [10, 20, 30, 200, 100, 50, 255, 255, 255, 0, 0, 0];
    let local = [255, 0, 0, 0, 255, 0, 0, 0, 255, 9, 9, 9];
    let mut out = Vec::new();
    {
        let mut encoder = gif::Encoder::new(&mut out, 6, 5, &global).unwrap();
        for &(left, top, width, height, interlaced) in images {
            let pixels = usize::from(width) * usize::from(height);
            let frame = gif::Frame {
                left,
                top,
                width,
                height,
                interlaced,
                transparent: Some(2),
                palette: (left % 2 == 1).then(|| local.to_vec()),
                buffer: Cow::Owned((0..pixels).map(|n| (n % 4) as u8).collect()),
                ..gif::Frame::default()
            };
            encoder.write_frame(&frame).unwrap();
        }
    }
    out
}

/// Every prefix of `bytes`, then every byte in turn set to 0xFF and with its top bit flipped,
/// then `cases` copies with one to four bytes set at random.
fn byte_damages(bytes: &[u8], seed: u64, cases: usize) -> Vec<Vec<u8>> {
    let mut all: Vec<Vec<u8>> = (0..bytes.len()).map(|end| bytes[..end].to_vec()).collect();
    for at in 0..bytes.len() {
        for value in [0xFF, bytes[at] ^ 0x80] {
            let mut damaged = bytes.to_vec();
            damaged[at] = value;
            all.push(damaged);
        }
    }
    let mut rng = Rng(seed);
    for _ in 0..cases {
        let mut damaged = bytes.to_vec();
        for _ in 0..1 + rng.below(4) {
            let at = rng.below(damaged.len());
            damaged[at] = rng.below(256) as u8;
        }
        all.push(damaged);
    }
    all
}

/// Imports `image`, then its damaged copies: each is refused or gives a picture within the limits,
/// none panics. WHY: a panic in the import ends the program and loses the drawing.
fn survives_damage(name: &str, image: &[u8], seed: u64) {
    assert!(import_picture(image).is_ok(), "{name} is a valid image");
    assert!(decode_animation(image).is_ok(), "{name} is a valid image");
    for case in byte_damages(image, seed, 150) {
        let shown = format!("{case:?}");
        // The images to convert are read by the same decoders: refused or sound, never a panic.
        match catch_unwind(AssertUnwindSafe(|| decode_animation(&case))) {
            Err(_) => panic!("the animation reading panicked on a damaged {name}: {shown}"),
            Ok(Ok(frames)) => {
                assert!(
                    !frames.is_empty() && frames.len() <= MAX_ANIMATION_FRAMES,
                    "{shown}"
                );
                for frame in &frames {
                    let bytes = frame.width as usize * frame.height as usize * 4;
                    assert_eq!(frame.rgba.len(), bytes, "{shown}");
                }
            }
            Ok(Err(_)) => {}
        }
        match catch_unwind(AssertUnwindSafe(|| import_picture(&case))) {
            Err(_) => panic!("the import panicked on a damaged {name}: {shown}"),
            Ok(Ok(imported)) => {
                let picture = imported.picture;
                assert!(picture.width() <= MAX_PICTURE_SIDE, "{shown}");
                assert!(picture.height() <= MAX_PICTURE_SIDE, "{shown}");
                let pixels = u64::from(picture.width()) * u64::from(picture.height());
                assert!(pixels <= MAX_PICTURE_PIXELS, "{shown}");
            }
            Ok(Err(_)) => {}
        }
    }
}

// One test for each image, so that they run side by side: the slow cases are those where the
// damage makes the image large and the decoder gets to work on it.

#[test]
fn damaged_jpegs_are_refused_or_imported_without_panicking() {
    survives_damage("JPEG", include_bytes!("data/plain.jpg"), 0x5eed_1001);
}

#[test]
fn damaged_turned_jpegs_are_refused_or_imported_without_panicking() {
    survives_damage(
        "turned JPEG",
        include_bytes!("data/orient6.jpg"),
        0x5eed_1002,
    );
}

#[test]
fn damaged_gray_jpegs_are_refused_or_imported_without_panicking() {
    survives_damage("gray JPEG", include_bytes!("data/gray.jpg"), 0x5eed_1003);
}

#[test]
fn damaged_cmyk_jpegs_are_refused_or_imported_without_panicking() {
    survives_damage("CMYK JPEG", include_bytes!("data/cmyk.jpg"), 0x5eed_1004);
}

#[test]
fn damaged_pngs_are_refused_or_imported_without_panicking() {
    use png::{BitDepth, ColorType};
    let rgba: Vec<u8> = (0..4 * 3 * 4).map(|n| (n * 37 % 251) as u8).collect();
    let sixteen: Vec<u8> = (0..4 * 3 * 4).map(|n| (n * 53 % 256) as u8).collect();
    let plain = small_png((4, 3), ColorType::Rgba, BitDepth::Eight, None, &rgba);
    survives_damage("RGBA PNG", &plain, 0x5eed_1005);
    let gray = small_png(
        (4, 3),
        ColorType::GrayscaleAlpha,
        BitDepth::Sixteen,
        None,
        &sixteen,
    );
    survives_damage("16-bit gray and alpha PNG", &gray, 0x5eed_1006);
    let palette = small_png(
        (4, 3),
        ColorType::Indexed,
        BitDepth::Four,
        Some((&[255, 0, 0, 0, 255, 0, 0, 0, 255], &[128, 0])),
        &[0x01, 0x20, 0x01, 0x20, 0x01, 0x20],
    );
    survives_damage("4-bit palette PNG", &palette, 0x5eed_1007);
}

#[test]
fn damaged_gifs_are_refused_or_imported_without_panicking() {
    let smaller = small_gif(&[(1, 2, 3, 2, false), (0, 0, 6, 5, false)]);
    survives_damage("GIF with a smaller image", &smaller, 0x5eed_1008);
    let interlaced = small_gif(&[(0, 0, 4, 8, true)]);
    survives_damage("interlaced GIF", &interlaced, 0x5eed_1009);
}
