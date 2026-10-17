//! Damaged files, made from valid ones by a fixed-seed generator: every reader answers with
//! an error or a value, never a panic, and every value read is written back unchanged.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use asciitect_core::{
    Cell, ColorId, Document, Font, GlyphId, Ink, Palette, Placement, Reference, Rgb, Tag,
};
use asciitect_io::{
    GifOptions, GifPlayback, export_gif, picture_from_rgba, read_font_file, read_project,
    write_font_file, write_project,
};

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
    assert!(text.starts_with("asciitect 3\n"));
    assert_eq!(read_project(&text), Ok(doc));
    for input in inputs(&text, 0x5eed_0004, 20000) {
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
