//! Generator of the built-in font library: converts the font sources committed under
//! `assets/library-src/` into the `.asciifont` files of `assets/library/`.
//!
//! `cargo run -p asciitect_io --example gen_library` rewrites every file and prints, per font,
//! its cell, its glyph count and the number of glyphs it could not keep. The tests of this
//! example (run by `cargo test`) check that the committed files are what the sources give and
//! that known glyphs come out pixel for pixel.

mod bdf;
mod hex;
mod otb;

use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

use asciitect_core::{Font, GlyphId};
use asciitect_io::write_font_file;

/// The code points kept from the big fonts (Unscii, Cozette): what a drawing can use and what
/// a text export shows elsewhere. Their private use area (U+E000 to U+F8FF: PETSCII and teletext
/// patterns, icons) is not in it, because those characters show nowhere else.
const SUBSET: [RangeInclusive<u32>; 6] = [
    0x20..=0x7E,       // printable ASCII
    0xA0..=0x17F,      // Latin-1 Supplement and Latin Extended-A
    0x2190..=0x21FF,   // Arrows
    0x2500..=0x25FF,   // Box Drawing, Block Elements and Geometric Shapes
    0x2600..=0x266F,   // Miscellaneous Symbols, up to the music notes
    0x1FB00..=0x1FBFF, // Symbols for Legacy Computing
];

/// How a source file is read.
enum Kind {
    Bdf,
    /// Eight pixels wide and `cell_h` rows high.
    Hex {
        cell_h: u32,
    },
    /// Bitmap OpenType: the only binary kind.
    Otb,
}

/// One generated font and where it comes from.
struct Recipe {
    /// The generated file, in `assets/library/`.
    file: &'static str,
    /// The source, relative to `assets/library-src/`.
    source: &'static str,
    kind: Kind,
    /// Keep only the code points of `SUBSET`.
    subset: bool,
}

const RECIPES: &[Recipe] = &[
    Recipe {
        file: "unscii-8.asciifont",
        source: "unscii/unscii-8.hex",
        kind: Kind::Hex { cell_h: 8 },
        subset: true,
    },
    Recipe {
        file: "unscii-16.asciifont",
        source: "unscii/unscii-16.hex",
        kind: Kind::Hex { cell_h: 16 },
        subset: true,
    },
    Recipe {
        file: "fixed-5x8.asciifont",
        source: "fixed/5x8.bdf",
        kind: Kind::Bdf,
        subset: false,
    },
    Recipe {
        file: "cozette-6x13.asciifont",
        source: "cozette/cozette.bdf",
        kind: Kind::Bdf,
        subset: true,
    },
    Recipe {
        file: "spleen-12x24.asciifont",
        source: "spleen/spleen-12x24.bdf",
        kind: Kind::Bdf,
        subset: false,
    },
    // The four fonts of VileR's pack keep every glyph they have (754: the "Plus" character set
    // without the controls): they are under CC BY-SA, so no subset, which would have to be
    // declared, and no retouched glyph, which would be an adaptation.
    Recipe {
        file: "cga-thin-8x8.asciifont",
        source: "viler/BmPlus_IBM_CGAthin.otb",
        kind: Kind::Otb,
        subset: false,
    },
    Recipe {
        file: "ega-8x14.asciifont",
        source: "viler/BmPlus_IBM_EGA_8x14.otb",
        kind: Kind::Otb,
        subset: false,
    },
    Recipe {
        file: "vga-8x16.asciifont",
        source: "viler/BmPlus_IBM_VGA_8x16.otb",
        kind: Kind::Otb,
        subset: false,
    },
    Recipe {
        file: "vga-9x16.asciifont",
        source: "viler/BmPlus_IBM_VGA_9x16.otb",
        kind: Kind::Otb,
        subset: false,
    },
];

/// Sources that are free to use only because of the notice they carry: the conversion stops if
/// the file no longer says it. (The X11 fonts are public domain by the `COPYRIGHT` property of
/// each file, and the page that explains it says "most of" them.)
const REQUIRED_NOTICES: &[(&str, &str)] = &[("fixed/5x8.bdf", "Public domain")];

/// A font read from a source file, with the code points of the glyphs it could not keep.
struct Converted {
    font: Font,
    skipped: Vec<u32>,
}

/// The character a glyph with this code point stands for, unless there is none to give: a
/// control (C0 or C1) cannot be drawn, and a surrogate or a value past U+10FFFF is no character.
fn usable_char(code: u32) -> Option<char> {
    if code < 0x20 || (0x7F..=0x9F).contains(&code) {
        return None;
    }
    char::from_u32(code)
}

/// Builds the font from the glyphs a reader kept. Every glyph's id is its code point and they
/// are inserted by ascending code point, whatever the order of the source.
fn assemble(
    cell_w: u32,
    cell_h: u32,
    mut glyphs: Vec<(char, Vec<bool>)>,
    skipped: Vec<u32>,
) -> Result<Converted, String> {
    glyphs.sort_by_key(|&(ch, _)| ch);
    let mut font = Font::new(cell_w, cell_h).map_err(|e| format!("cell {cell_w}x{cell_h}: {e}"))?;
    for (ch, bits) in glyphs {
        font.insert(GlyphId(ch as u32), Some(ch), bits)
            .map_err(|e| format!("U+{:04X}: {e}", ch as u32))?;
    }
    Ok(Converted { font, skipped })
}

/// `file` in the `assets/<folder>/` of this crate.
fn asset_path(folder: &str, file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(folder)
        .join(file)
}

/// Where a generated font lives.
fn library_path(file: &str) -> PathBuf {
    asset_path("library", file)
}

/// Where a source lives.
fn source_path(source: &str) -> PathBuf {
    asset_path("library-src", source)
}

fn in_subset(code: u32) -> bool {
    SUBSET.iter().any(|range| range.contains(&code))
}

/// The glyphs of `font` that are in `SUBSET`, in the same order.
fn restrict(font: &Font) -> Result<Font, String> {
    let mut kept = Font::new(font.cell_w(), font.cell_h()).map_err(|e| e.to_string())?;
    for glyph in font.glyphs().iter().filter(|glyph| in_subset(glyph.id().0)) {
        kept.insert(glyph.id(), glyph.ch(), glyph.bits().to_vec())
            .map_err(|e| e.to_string())?;
    }
    Ok(kept)
}

/// Fails unless `text`, the content of `source`, carries the notice `REQUIRED_NOTICES` asks of
/// it in its `COPYRIGHT` property.
fn check_notice(source: &str, text: &str) -> Result<(), String> {
    let Some((_, required)) = REQUIRED_NOTICES.iter().find(|(name, _)| *name == source) else {
        return Ok(());
    };
    match bdf::copyright(text) {
        Some(notice) if notice.contains(required) => Ok(()),
        found => Err(format!(
            "the file must carry \"{required}\" in its COPYRIGHT property, which is {found:?}: \
             its licence is no longer established"
        )),
    }
}

/// Reads the content of the source of `recipe`: the text kinds also have to be UTF-8 and to carry
/// the notice that `REQUIRED_NOTICES` asks of them, which the binary kind cannot.
fn read_source(recipe: &Recipe, bytes: &[u8]) -> Result<Converted, String> {
    let source_text = || {
        let text = std::str::from_utf8(bytes).map_err(|e| format!("not UTF-8 text: {e}"))?;
        check_notice(recipe.source, text)?;
        Ok::<_, String>(text)
    };
    match recipe.kind {
        Kind::Bdf => bdf::read(source_text()?),
        Kind::Hex { cell_h } => hex::read(source_text()?, cell_h),
        Kind::Otb => otb::read(bytes),
    }
}

/// Reads the source of `recipe` and applies its subset.
fn convert(recipe: &Recipe) -> Result<Converted, String> {
    let path = source_path(recipe.source);
    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    convert_bytes(recipe, &bytes)
}

/// `convert`, from the content of the source.
fn convert_bytes(recipe: &Recipe, bytes: &[u8]) -> Result<Converted, String> {
    let converted = read_source(recipe, bytes).map_err(|e| format!("{}: {e}", recipe.source))?;
    if !recipe.subset {
        return Ok(converted);
    }
    Ok(Converted {
        font: restrict(&converted.font)?,
        ..converted
    })
}

fn main() {
    for recipe in RECIPES {
        let Converted { font, skipped } =
            convert(recipe).unwrap_or_else(|e| panic!("{}: {e}", recipe.file));
        let path = library_path(recipe.file);
        std::fs::write(&path, write_font_file(&font))
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        println!(
            "{:<24} cell {}x{}  {:>5} glyphs  {:>4} skipped",
            recipe.file,
            font.cell_w(),
            font.cell_h(),
            font.glyphs().len(),
            skipped.len()
        );
    }
}

/// The committed `.asciifont` file, parsed.
#[cfg(test)]
fn committed(file: &str) -> Font {
    let text = std::fs::read_to_string(library_path(file)).unwrap_or_else(|e| {
        panic!("{file}: {e}: run `cargo run -p asciitect_io --example gen_library`")
    });
    asciitect_io::read_font_file(&text).unwrap_or_else(|e| panic!("{file}: {e}"))
}

/// The glyph rows of `ch` as text, `#` for a lit pixel and `.` for an unlit one.
#[cfg(test)]
fn rows(font: &Font, ch: char) -> Vec<String> {
    let id = font
        .by_char(ch)
        .unwrap_or_else(|| panic!("the font has no glyph for {ch:?}"));
    (0..font.cell_h())
        .map(|y| {
            (0..font.cell_w())
                .map(|x| if font.pixel(id, x, y) { '#' } else { '.' })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Glyphs transcribed BY HAND from the source text, never copied from what the generator
    /// writes: the hex digits of a `.hex` line, or the `BITMAP` rows of a BDF glyph placed by
    /// its `BBX` and the font's `FONT_ASCENT`.
    const REFERENCES: &[(&str, char, &[&str])] = &[
        // unscii-8.hex, 00041:183C66667E666600
        (
            "unscii-8.asciifont",
            'A',
            &[
                "...##...", "..####..", ".##..##.", ".##..##.", ".######.", ".##..##.", ".##..##.",
                "........",
            ],
        ),
        // unscii-16.hex, 00041:0000183C6666667E6666666666000000
        (
            "unscii-16.asciifont",
            'A',
            &[
                "........", "........", "...##...", "..####..", ".##..##.", ".##..##.", ".##..##.",
                ".######.", ".##..##.", ".##..##.", ".##..##.", ".##..##.", ".##..##.", "........",
                "........", "........",
            ],
        ),
        // 5x8.bdf (ascent 7), 'A': BBX 5 8 0 -1, rows 00 60 90 90 F0 90 90 00
        (
            "fixed-5x8.asciifont",
            'A',
            &[
                ".....", ".##..", "#..#.", "#..#.", "####.", "#..#.", "#..#.", ".....",
            ],
        ),
        // 5x8.bdf, 'g': BBX 5 8 0 -1, rows 00 00 00 60 90 70 10 60
        (
            "fixed-5x8.asciifont",
            'g',
            &[
                ".....", ".....", ".....", ".##..", "#..#.", ".###.", "...#.", ".##..",
            ],
        ),
        // cozette.bdf (ascent 10), 'A': BBX 5 8 1 0, rows 70 88 88 88 F8 88 88 88: the box
        // starts at row 10 - (0 + 8) = 2 and at column 1
        (
            "cozette-6x13.asciifont",
            'A',
            &[
                "......", "......", "..###.", ".#...#", ".#...#", ".#...#", ".#####", ".#...#",
                ".#...#", ".#...#", "......", "......", "......",
            ],
        ),
        // cozette.bdf, 'g': BBX 5 9 1 -3, rows 78 88 88 88 88 78 08 08 70: the box starts at
        // row 10 - (-3 + 9) = 4
        (
            "cozette-6x13.asciifont",
            'g',
            &[
                "......", "......", "......", "......", "..####", ".#...#", ".#...#", ".#...#",
                ".#...#", "..####", ".....#", ".....#", "..###.",
            ],
        ),
        // cozette.bdf, '4': BBX 6 8 1 0, rows 08 18 28 48 88 FC 08 08. The box is six pixels
        // wide from column 1, so the last pixel of the FC bar is in column 6, past the 6-pixel
        // cell: it is cut (the bar keeps columns 1 to 5).
        (
            "cozette-6x13.asciifont",
            '4',
            &[
                "......", "......", ".....#", "....##", "...#.#", "..#..#", ".#...#", ".#####",
                ".....#", ".....#", "......", "......", "......",
            ],
        ),
        // spleen-12x24.bdf (ascent 19), 'A': BBX 12 24 0 -5, so the box is the whole cell; each
        // row is 2 bytes of which the first 12 bits count: 1F80 30C0 6060 7FE0 0000
        (
            "spleen-12x24.asciifont",
            'A',
            &[
                "............",
                "............",
                "............",
                "............",
                "...######...",
                "..##....##..",
                ".##......##.",
                ".##......##.",
                ".##......##.",
                ".##......##.",
                ".##......##.",
                ".##########.",
                ".##......##.",
                ".##......##.",
                ".##......##.",
                ".##......##.",
                ".##......##.",
                ".##......##.",
                ".##......##.",
                "............",
                "............",
                "............",
                "............",
                "............",
            ],
        ),
        // BmPlus_IBM_CGAthin.otb (EBDT, bit-packed rows): 'A' is an 8x8 picture, bearing (0, 7)
        // with an ascent of 7 (hhea 700 of 800 units at 8 pixels per em), so it starts at row
        // 7 - 7 = 0. Its bytes: 18 24 42 42 7E 42 42 00
        (
            "cga-thin-8x8.asciifont",
            'A',
            &[
                "...##...", "..#..#..", ".#....#.", ".#....#.", ".######.", ".#....#.", ".#....#.",
                "........",
            ],
        ),
        // BmPlus_IBM_VGA_8x16.otb, U+2581: an 8x2 picture, bytes FF FF, whose top edge is one
        // pixel below the baseline (bearing -1) and the ascent is 12 (hhea 1200 of 1600 units at
        // 16 pixels per em): it starts at row 12 + 1 = 13.
        (
            "vga-8x16.asciifont",
            '\u{2581}',
            &[
                "........", "........", "........", "........", "........", "........", "........",
                "........", "........", "........", "........", "........", "........", "########",
                "########", "........",
            ],
        ),
        // BmPlus_IBM_VGA_8x16.otb, U+013D: a 7x11 picture (77 bits, packed in 10 bytes: 07 ED
        // B3 06 0C 18 30 62 CF F8), bearing (0, 11): it starts at row 12 - 11 = 1 and is 7 pixels
        // wide in an 8-pixel cell.
        (
            "vga-8x16.asciifont",
            '\u{13D}',
            &[
                "........", ".....##.", "####.##.", ".##.##..", ".##.....", ".##.....", ".##.....",
                ".##.....", ".##.....", ".##...#.", ".##..##.", "#######.", "........", "........",
                "........", "........",
            ],
        ),
    ];

    #[test]
    fn the_committed_library_is_what_the_sources_give() {
        for recipe in RECIPES {
            // `assert!`, not `assert_eq!`: a failure must not print thousands of glyphs.
            assert!(
                committed(recipe.file) == convert(recipe).unwrap().font,
                "{}: run `cargo run -p asciitect_io --example gen_library` and commit",
                recipe.file
            );
        }
    }

    #[test]
    fn known_glyphs_are_converted_exactly() {
        for (file, ch, expected) in REFERENCES {
            assert_eq!(rows(&committed(file), *ch), *expected, "{file} {ch}");
        }
    }

    #[test]
    fn every_full_block_fills_its_cell() {
        for recipe in RECIPES {
            let font = convert(recipe).unwrap().font;
            // A font without a full block is not an error here; the library tests of the
            // program pin which boxes and blocks each font has.
            let Some(block) = font.by_char('█') else {
                continue;
            };
            let missing = (0..font.cell_h())
                .flat_map(|y| (0..font.cell_w()).map(move |x| (x, y)))
                .filter(|&(x, y)| !font.pixel(block, x, y))
                .count();
            assert_eq!(missing, 0, "{}: █ leaves pixels unlit", recipe.file);
        }
    }

    #[test]
    fn cells_are_the_announced_sizes() {
        for (file, cell) in [
            ("unscii-8.asciifont", (8, 8)),
            ("unscii-16.asciifont", (8, 16)),
            ("fixed-5x8.asciifont", (5, 8)),
            ("cozette-6x13.asciifont", (6, 13)),
            ("spleen-12x24.asciifont", (12, 24)),
            ("cga-thin-8x8.asciifont", (8, 8)),
            ("ega-8x14.asciifont", (8, 14)),
            ("vga-8x16.asciifont", (8, 16)),
            ("vga-9x16.asciifont", (9, 16)),
        ] {
            let font = committed(file);
            assert_eq!((font.cell_w(), font.cell_h()), cell, "{file}");
        }
    }

    #[test]
    fn every_font_has_printable_ascii_and_its_ids_are_code_points() {
        for recipe in RECIPES {
            let font = committed(recipe.file);
            for code in 0x20..=0x7E {
                assert!(
                    font.contains(GlyphId(code)),
                    "{}: U+{code:04X}",
                    recipe.file
                );
            }
            for glyph in font.glyphs() {
                assert_eq!(
                    glyph.ch(),
                    char::from_u32(glyph.id().0),
                    "{}: glyph {}",
                    recipe.file,
                    glyph.id().0
                );
            }
        }
    }

    #[test]
    fn a_subset_font_has_nothing_outside_the_subset() {
        for recipe in RECIPES.iter().filter(|recipe| recipe.subset) {
            for glyph in committed(recipe.file).glyphs() {
                assert!(
                    in_subset(glyph.id().0),
                    "{}: U+{:04X}",
                    recipe.file,
                    glyph.id().0
                );
            }
        }
    }

    /// The 'A' of the IBM VGA ROM font (8x16). The rows are the ones the plan gives, not read
    /// back from the generated file.
    const VGA_A: [&str; 16] = [
        "........", "........", "...#....", "..###...", ".##.##..", "##...##.", "##...##.",
        "#######.", "##...##.", "##...##.", "##...##.", "##...##.", "........", "........",
        "........", "........",
    ];

    #[test]
    fn the_vga_a_is_the_rom_a() {
        let vga = committed("vga-8x16.asciifont");
        assert_eq!((vga.cell_w(), vga.cell_h()), (8, 16));
        assert_eq!(rows(&vga, 'A'), VGA_A);
        let nine = committed("vga-9x16.asciifont");
        assert_eq!((nine.cell_w(), nine.cell_h()), (9, 16));
        let with_ninth: Vec<String> = VGA_A.iter().map(|row| format!("{row}.")).collect();
        assert_eq!(rows(&nine, 'A'), with_ninth);
    }

    #[test]
    fn the_nine_dot_vga_draws_box_lines_through_its_ninth_column() {
        let lit: Vec<usize> = rows(&committed("vga-9x16.asciifont"), '─')
            .iter()
            .map(|row| row.matches('#').count())
            .collect();
        assert_eq!(lit.iter().filter(|&&n| n == 9).count(), 1);
        assert_eq!(lit.iter().sum::<usize>(), 9);
    }

    #[test]
    fn the_ega_a_is_the_rom_a() {
        assert_eq!(
            rows(&committed("ega-8x14.asciifont"), 'A'),
            [
                "........", "........", "...#....", "..###...", ".##.##..", "##...##.", "##...##.",
                "#######.", "##...##.", "##...##.", "##...##.", "........", "........", "........",
            ]
        );
    }

    #[test]
    fn fixed_is_converted_only_while_its_file_says_public_domain() {
        let free = "STARTFONT 2.1\nCOPYRIGHT \"Public domain font.  Share and enjoy.\"\n";
        assert_eq!(check_notice("fixed/5x8.bdf", free), Ok(()));
        let owned = free.replace("Public domain font.  Share and enjoy.", "(c) Somebody");
        assert!(check_notice("fixed/5x8.bdf", &owned).is_err());
        assert!(check_notice("fixed/5x8.bdf", "STARTFONT 2.1\n").is_err());
        // The other sources are covered by a licence file, not by a property.
        assert_eq!(check_notice("cozette/cozette.bdf", &owned), Ok(()));
    }

    #[test]
    fn the_conversion_of_fixed_stops_when_the_notice_is_gone() {
        let fixed = RECIPES
            .iter()
            .find(|recipe| recipe.source == "fixed/5x8.bdf")
            .unwrap();
        let source = std::fs::read_to_string(source_path(fixed.source)).unwrap();
        assert!(convert_bytes(fixed, source.as_bytes()).is_ok());
        let altered = source.replace("Public domain", "Some rights reserved");
        let error = convert_bytes(fixed, altered.as_bytes()).err().unwrap();
        assert!(error.contains("COPYRIGHT"), "{error}");
    }
}
