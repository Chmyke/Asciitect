use std::sync::LazyLock;

use asciitect_core::Font;

use crate::fontfile::read_font_file;

const DEFAULT_FONT: &str = include_str!("../assets/default.asciifont");

/// Where the built-in font comes from, as the window shows it.
pub const DEFAULT_FONT_CREDIT: &str = "Font8x8 comes from font8x8 by Daniel Hepper, after the IBM VGA fonts and the work of Marcel Sondaar. Its glyphs are in the public domain.";

/// The font every new document starts with: 8x8, ASCII with Latin-1, box drawing and blocks.
pub fn default_font() -> Font {
    read_font_file(DEFAULT_FONT).expect("the built-in font is valid")
}

/// A font offered without a file: its name in the list, where it comes from, and its glyphs.
pub struct BuiltinFont {
    pub name: &'static str,
    /// What the window of credits says about this font.
    pub credit: &'static str,
    pub font: Font,
}

const FIXED_CREDIT: &str =
    "Fixed 5×8 comes from the misc-fixed fonts of X11, in the public domain.";
const UNSCII_CREDIT: &str = "Unscii 8 and Unscii 16 are by viznut, in the public domain.";
const VILER_CREDIT: &str = "CGA Thin 8×8, EGA 8×14, VGA 8×16 and VGA 9×16 come from the Ultimate Oldschool PC Font Pack by VileR (int10h.org), after the fonts of IBM PCs, under the CC BY-SA 4.0 license; converted without changing a glyph.";
const COZETTE_CREDIT: &str = "Cozette is by Ines, under the MIT license.";
const SPLEEN_CREDIT: &str = "Spleen 12×24 is by Frederic Cambus, under the BSD 2-Clause license.";

/// A font of the library as it is written in the program: its name, its credit and its
/// `.asciifont` text. The files are made by `examples/gen_library`; Font8x8 is the default font,
/// made by `examples/gen_default_font.rs`. The text of every credit and of every licence is in
/// `assets/library/NOTICES.txt`, which a test holds to this table.
struct Source {
    name: &'static str,
    credit: &'static str,
    text: &'static str,
}

/// The library, in the order the list shows it.
const LIBRARY: [Source; 10] = [
    Source {
        name: "Font8x8",
        credit: DEFAULT_FONT_CREDIT,
        text: DEFAULT_FONT,
    },
    Source {
        name: "Fixed 5×8",
        credit: FIXED_CREDIT,
        text: include_str!("../assets/library/fixed-5x8.asciifont"),
    },
    Source {
        name: "Unscii 8",
        credit: UNSCII_CREDIT,
        text: include_str!("../assets/library/unscii-8.asciifont"),
    },
    Source {
        name: "CGA Thin 8×8",
        credit: VILER_CREDIT,
        text: include_str!("../assets/library/cga-thin-8x8.asciifont"),
    },
    Source {
        name: "Cozette",
        credit: COZETTE_CREDIT,
        text: include_str!("../assets/library/cozette-6x13.asciifont"),
    },
    Source {
        name: "EGA 8×14",
        credit: VILER_CREDIT,
        text: include_str!("../assets/library/ega-8x14.asciifont"),
    },
    Source {
        name: "Unscii 16",
        credit: UNSCII_CREDIT,
        text: include_str!("../assets/library/unscii-16.asciifont"),
    },
    Source {
        name: "VGA 8×16",
        credit: VILER_CREDIT,
        text: include_str!("../assets/library/vga-8x16.asciifont"),
    },
    Source {
        name: "VGA 9×16",
        credit: VILER_CREDIT,
        text: include_str!("../assets/library/vga-9x16.asciifont"),
    },
    Source {
        name: "Spleen 12×24",
        credit: SPLEEN_CREDIT,
        text: include_str!("../assets/library/spleen-12x24.asciifont"),
    },
];

static BUILTIN_FONTS: LazyLock<Vec<BuiltinFont>> = LazyLock::new(|| {
    LIBRARY
        .iter()
        .map(|source| BuiltinFont {
            name: source.name,
            credit: source.credit,
            font: read_font_file(source.text).unwrap_or_else(|error| {
                panic!("the built-in font {} is invalid: {error}", source.name)
            }),
        })
        .collect()
});

/// The fonts offered without a file, in the order of the list. They are read on first use and
/// kept for the life of the process.
pub fn builtin_fonts() -> &'static [BuiltinFont] {
    &BUILTIN_FONTS
}

/// What the window of credits says about the fonts of the library: each credit once, in the
/// order of the list (fonts of one family share theirs, and it stays at the first of them). The
/// default font's comes first. It does not read the fonts.
pub fn font_credits() -> Vec<&'static str> {
    let mut credits = Vec::new();
    for source in &LIBRARY {
        if !credits.contains(&source.credit) {
            credits.push(source.credit);
        }
    }
    credits
}

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use super::*;
    use crate::{read_project, write_project};
    use asciitect_core::{Cell, ColorId, Document, GlyphId, Ink, Session, cell_char};

    /// A drawing made before the font grew: printable ASCII only, with an `A` in its first cell.
    fn older_drawing() -> Document {
        let mut older = Font::new(8, 8).unwrap();
        for glyph in default_font().glyphs().iter().filter(|g| g.id().0 <= 0x7e) {
            older
                .insert(glyph.id(), glyph.ch(), glyph.bits().to_vec())
                .unwrap();
        }
        assert_eq!(older.glyphs().len(), 95);
        let a = older.by_char('A').unwrap();
        let mut doc = Document::new(4, 1, older).unwrap();
        let cell = Cell {
            ink: Some(Ink {
                glyph: a,
                fg: ColorId(0),
            }),
            bg: None,
        };
        doc.cel_mut(0, 0).unwrap().set(0, 0, cell);
        doc
    }

    #[test]
    fn the_credit_names_the_source_of_the_font() {
        assert!(DEFAULT_FONT_CREDIT.contains("font8x8"));
        assert!(DEFAULT_FONT_CREDIT.contains("public domain"));
    }

    /// How much of the box drawing and block characters a font has (spec section 4).
    enum Boxes {
        /// Every character of U+2500..=U+259F.
        Full,
        /// The 48 characters of code page 437, and none of the shapes the preview marks as
        /// missing (`ABSENT_FROM_PC`). VileR's fonts also carry ▁ (U+2581), which is harmless.
        Pc,
    }

    /// (name, cell width, cell height, glyph count, boxes), in the order of the list. The counts
    /// are those the generator printed; a font found below "Full" gets the level its file really
    /// has.
    const EXPECTED: [(&str, u32, u32, usize, Boxes); 10] = [
        ("Font8x8", 8, 8, 351, Boxes::Full),
        ("Fixed 5×8", 5, 8, 1425, Boxes::Full),
        ("Unscii 8", 8, 8, 850, Boxes::Full),
        ("CGA Thin 8×8", 8, 8, 754, Boxes::Pc),
        ("Cozette", 6, 13, 977, Boxes::Full),
        ("EGA 8×14", 8, 14, 754, Boxes::Pc),
        ("Unscii 16", 8, 16, 847, Boxes::Full),
        ("VGA 8×16", 8, 16, 754, Boxes::Pc),
        ("VGA 9×16", 9, 16, 754, Boxes::Pc),
        ("Spleen 12×24", 12, 24, 925, Boxes::Full),
    ];

    /// The 40 rules and 8 blocks of code page 437.
    const PC_SET: &str = "─│┌┐└┘├┤┬┴┼═║╒╓╔╕╖╗╘╙╚╛╜╝╞╟╠╡╢╣╤╥╦╧╨╩╪╫╬▀▄█▌▐░▒▓";

    /// What a font of the PC does not draw among the box and block characters the preview shows.
    const ABSENT_FROM_PC: &str = "╭━╮▖▗▘▝";

    const BOX_AND_BLOCK_CODES: std::ops::RangeInclusive<u32> = 0x2500..=0x259f;

    fn named(name: &str) -> &'static BuiltinFont {
        builtin_fonts()
            .iter()
            .find(|entry| entry.name == name)
            .unwrap_or_else(|| panic!("no built-in font is named {name}"))
    }

    /// The pixels `font` draws for `ch`; `None` when it has no glyph for it.
    fn bits_of(font: &Font, ch: char) -> Option<&[bool]> {
        font.by_char(ch)
            .and_then(|id| font.get(id))
            .map(|glyph| glyph.bits())
    }

    fn drawn_with(glyph: GlyphId) -> Cell {
        Cell {
            ink: Some(Ink {
                glyph,
                fg: ColorId(0),
            }),
            bg: None,
        }
    }

    #[test]
    fn the_library_lists_the_ten_fonts_in_order_with_their_cells_and_counts() {
        let library = builtin_fonts();
        assert_eq!(library.len(), EXPECTED.len());
        for (entry, (name, cell_w, cell_h, count, _)) in library.iter().zip(&EXPECTED) {
            assert_eq!(entry.name, *name);
            assert_eq!(
                (entry.font.cell_w(), entry.font.cell_h()),
                (*cell_w, *cell_h),
                "{name} cell"
            );
            assert_eq!(entry.font.glyphs().len(), *count, "{name} glyphs");
        }
        assert_eq!(library[0].font, default_font());
        assert_eq!(library[0].credit, DEFAULT_FONT_CREDIT);
        let mut names: Vec<_> = library.iter().map(|entry| entry.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), library.len(), "the names are unique");
        assert!(
            library.iter().all(|entry| !entry.name.contains("Tall")),
            "the stretched 8×16 is gone"
        );
    }

    #[test]
    fn every_font_has_printable_ascii_and_ids_equal_to_codes() {
        for entry in builtin_fonts() {
            for code in 0x20..=0x7eu32 {
                let ch = char::from_u32(code).unwrap();
                assert_eq!(
                    entry.font.by_char(ch),
                    Some(GlyphId(code)),
                    "{} lacks {ch:?}",
                    entry.name
                );
            }
            for glyph in entry.font.glyphs() {
                assert_eq!(
                    glyph.ch().map(u32::from),
                    Some(glyph.id().0),
                    "{}: glyph {} is not its own code",
                    entry.name,
                    glyph.id().0
                );
            }
        }
    }

    #[test]
    fn full_fonts_have_every_box_and_block_and_pc_fonts_the_437_set() {
        assert_eq!(PC_SET.chars().count(), 48);
        for (name, _, _, _, boxes) in &EXPECTED {
            let font = &named(name).font;
            let has = |code: u32| font.by_char(char::from_u32(code).unwrap()).is_some();
            match boxes {
                Boxes::Full => {
                    for code in BOX_AND_BLOCK_CODES {
                        assert!(has(code), "{name} lacks U+{code:04X}");
                    }
                }
                Boxes::Pc => {
                    for ch in PC_SET.chars() {
                        assert!(has(ch as u32), "{name} lacks {ch}");
                    }
                    for ch in ABSENT_FROM_PC.chars() {
                        assert!(!has(ch as u32), "{name} has {ch}");
                    }
                }
            }
        }
    }

    #[test]
    fn unscii_and_cozette_have_nothing_in_the_private_use_area() {
        for name in ["Unscii 8", "Unscii 16", "Cozette"] {
            for glyph in named(name).font.glyphs() {
                let code = glyph.id().0;
                assert!(
                    !(0xe000..=0xf8ff).contains(&code) && code < 0xf0000,
                    "{name} has U+{code:04X}, in a private use area"
                );
            }
        }
    }

    #[test]
    fn two_fonts_of_the_same_cell_differ_on_half_the_letters_and_digits() {
        let letters_and_digits: Vec<char> = ('A'..='Z').chain('a'..='z').chain('0'..='9').collect();
        assert_eq!(letters_and_digits.len(), 62);
        let library = builtin_fonts();
        let mut pairs = 0;
        for (index, first) in library.iter().enumerate() {
            for second in &library[index + 1..] {
                let cell = |entry: &BuiltinFont| (entry.font.cell_w(), entry.font.cell_h());
                if cell(first) != cell(second) {
                    continue;
                }
                pairs += 1;
                let differing = letters_and_digits
                    .iter()
                    .filter(|&&ch| bits_of(&first.font, ch) != bits_of(&second.font, ch))
                    .count();
                println!(
                    "{} / {}: {differing} of 62 letters and digits differ",
                    first.name, second.name
                );
                assert!(
                    differing >= 31,
                    "{} and {} share their cell and differ on only {differing} of 62 letters and digits",
                    first.name,
                    second.name
                );
            }
        }
        assert_eq!(pairs, 4, "three 8×8 fonts and two 8×16 fonts share a cell");
    }

    const NOTICES: &str = include_str!("../assets/library/NOTICES.txt");

    #[test]
    fn every_credit_and_the_licence_texts_are_in_the_notices() {
        for credit in font_credits() {
            assert!(NOTICES.contains(credit), "{credit}");
        }
        for marker in [
            "Permission is hereby granted",
            "Redistributions of source code",
            "creativecommons.org/licenses/by-sa/4.0",
        ] {
            assert!(NOTICES.contains(marker), "{marker}");
        }
        assert_eq!(font_credits().len(), 6);
        assert_eq!(font_credits()[0], DEFAULT_FONT_CREDIT);
    }

    #[test]
    fn the_notices_carry_the_licence_files_and_the_holders_of_the_fonts() {
        // The licence files are those of the sources; they are copied whole, not retyped.
        for licence in [
            include_str!("../assets/library-src/cozette/LICENSE"),
            include_str!("../assets/library-src/spleen/LICENSE"),
        ] {
            assert!(NOTICES.contains(licence.trim_end()), "{licence}");
        }
        for line in [
            "Copyright (c) 2020, Ines",
            "Copyright (c) 2018-2026, Frederic Cambus",
            "(c) 2016-2020 VileR",
            "https://int10h.org/oldschool-pc-fonts/",
            // CC BY-SA 4.0 3(a)(1)(A)(iv): a notice that refers to the disclaimer of warranties.
            "without warranty of any kind; see section 5 of the license",
        ] {
            assert!(NOTICES.contains(line), "{line}");
        }
    }

    #[test]
    fn every_font_is_credited_by_name_and_each_credit_is_listed_once_in_the_order_of_the_list() {
        // By the name the list shows: three fonts of the library are 8×8, and the credits name
        // each of them as the person reads it there.
        for entry in builtin_fonts() {
            assert!(
                entry.credit.contains(entry.name),
                "the credit of {} does not name it: {}",
                entry.name,
                entry.credit
            );
        }
        let authors = ["font8x8", "Fixed", "Unscii", "VileR", "Cozette", "Spleen"];
        let credits = font_credits();
        assert_eq!(credits.len(), authors.len());
        for (credit, author) in credits.iter().zip(authors) {
            assert!(credit.contains(author), "{author}: {credit}");
        }
    }

    #[test]
    fn the_library_is_read_once() {
        assert!(std::ptr::eq(builtin_fonts(), builtin_fonts()));
    }

    #[test]
    fn the_library_stays_light_to_download() {
        use flate2::{Compression, write::GzEncoder};
        use std::io::Write;

        let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
        for source in LIBRARY {
            encoder.write_all(source.text.as_bytes()).unwrap();
        }
        let gzipped = encoder.finish().unwrap().len();
        println!("the ten fonts weigh {gzipped} bytes gzipped (limit 300000)");
        assert!(gzipped < 300_000, "the fonts weigh {gzipped} bytes gzipped");
    }

    #[test]
    fn a_drawing_made_with_the_removed_tall_font_keeps_it() {
        // "Font8x8 Tall 8×16" was offered once: the 8×8 font with every row doubled.
        let original = default_font();
        let mut tall = Font::new(8, 16).unwrap();
        for glyph in original.glyphs() {
            let bits = glyph
                .bits()
                .chunks(8)
                .flat_map(|row| [row, row])
                .flatten()
                .copied()
                .collect();
            tall.insert(glyph.id(), glyph.ch(), bits).unwrap();
        }
        let mut doc = Document::new(4, 1, tall.clone()).unwrap();
        let a = tall.by_char('A').unwrap();
        doc.cel_mut(0, 0).unwrap().set(0, 0, drawn_with(a));
        let reopened = read_project(&write_project(&doc)).unwrap();
        assert_eq!(reopened.font, tall, "the drawing keeps its own font");
        let cell = reopened.flatten_cell(0, 0, 0).unwrap();
        assert_eq!(cell_char(&reopened.font, cell), Some('A'));
    }

    #[test]
    fn applying_a_pc_font_keeps_glyphs_it_does_not_have() {
        let rich = &named("Unscii 16").font;
        let pc = &named("VGA 8×16").font;
        let arc = rich.by_char('╭').unwrap();
        assert!(
            pc.by_char('╭').is_none(),
            "the PC font has no rounded corner"
        );
        let mut doc = Document::new(4, 1, rich.clone()).unwrap();
        doc.cel_mut(0, 0).unwrap().set(0, 0, drawn_with(arc));
        let mut session = Session::new(doc);
        session.use_font(pc.clone()).unwrap();
        let doc = session.doc();
        assert_eq!((doc.font.cell_w(), doc.font.cell_h()), (8, 16));
        let cell = doc.flatten_cell(0, 0, 0).unwrap();
        assert_eq!(cell_char(&doc.font, cell), Some('╭'), "the glyph stays");
        assert_eq!(
            bits_of(&doc.font, '╭'),
            bits_of(rich, '╭'),
            "and is drawn as it was"
        );
        assert_eq!(
            bits_of(&doc.font, 'A'),
            bits_of(pc, 'A'),
            "the letters the font has take its shape"
        );
    }

    #[test]
    fn covers_ascii_latin_box_and_block_with_ids_equal_to_codes() {
        let font = default_font();
        assert_eq!((font.cell_w(), font.cell_h()), (8, 8));
        let ranges = [
            0x20..=0x7eu32,
            0xa0..=0xff,
            0x2500..=0x257f,
            0x2580..=0x259f,
        ];
        let expected: usize = ranges.iter().map(|range| range.clone().count()).sum();
        assert_eq!(font.glyphs().len(), expected, "351 glyphs");
        for code in ranges.into_iter().flatten() {
            let ch = char::from_u32(code).unwrap();
            assert_eq!(font.by_char(ch), Some(GlyphId(code)), "U+{code:04X}");
        }
    }

    #[test]
    fn the_drawing_glyphs_look_like_what_they_name() {
        let font = default_font();
        let lit_in = |ch: char, xs: Range<u32>, ys: Range<u32>| {
            let id = font.by_char(ch).unwrap();
            ys.flat_map(|y| xs.clone().map(move |x| (x, y)))
                .filter(|&(x, y)| font.pixel(id, x, y))
                .count()
        };
        let lit = |ch: char| lit_in(ch, 0..8, 0..8);
        assert_eq!(lit('█'), 64, "full block");
        assert_eq!(lit('▀'), 32, "upper half block");
        assert_eq!(
            lit_in('▀', 0..8, 0..4),
            32,
            "the upper half is the top rows"
        );
        assert_eq!(lit_in('▀', 0..8, 4..8), 0);
        assert_eq!(
            lit_in('▌', 0..4, 0..8),
            32,
            "the left half is the left columns"
        );
        assert_eq!(lit_in('▌', 4..8, 0..8), 0);
        assert!(
            lit('░') < lit('▒') && lit('▒') < lit('▓'),
            "shades get denser"
        );
        let line = font.by_char('─').unwrap();
        assert!(
            (0..8).all(|x| (0..8).any(|y| font.pixel(line, x, y))),
            "a horizontal line spans the cell"
        );
        let accent = |ch: char| {
            let id = font.by_char(ch).unwrap();
            (0..2).any(|y| (0..8).any(|x| font.pixel(id, x, y)))
        };
        assert!(
            accent('é') && !accent('e'),
            "the accent sits in the top rows"
        );
    }

    #[test]
    fn reapplying_the_built_in_font_keeps_the_letters_of_an_older_drawing() {
        let mut session = Session::new(older_drawing());
        session.use_font(default_font()).unwrap();
        let doc = session.doc();
        let relit = doc.flatten_cell(0, 0, 0).unwrap();
        assert_eq!(cell_char(&doc.font, relit), Some('A'));
        assert!(
            doc.font.by_char('█').is_some(),
            "the blocks are now available"
        );
    }

    #[test]
    fn an_older_project_opens_with_the_font_it_carries() {
        let doc = read_project(&write_project(&older_drawing())).unwrap();
        assert_eq!(
            doc.font.glyphs().len(),
            95,
            "the built-in font does not leak in"
        );
        assert!(doc.font.by_char('█').is_none());
        let cell = doc.flatten_cell(0, 0, 0).unwrap();
        assert_eq!(cell_char(&doc.font, cell), Some('A'));
    }

    #[test]
    fn glyphs_are_upright_and_not_mirrored() {
        let font = default_font();
        let lit = |ch: char, xs: Range<u32>, ys: Range<u32>| {
            let id = font.by_char(ch).unwrap();
            ys.flat_map(|y| xs.clone().map(move |x| (x, y)))
                .filter(|&(x, y)| font.pixel(id, x, y))
                .count()
        };
        assert!(
            lit('L', 0..4, 0..8) > lit('L', 4..8, 0..8),
            "L is heavier on its left"
        );
        assert!(
            lit('_', 0..8, 4..8) > 0,
            "underscore sits in the bottom half"
        );
        assert_eq!(lit('_', 0..8, 0..4), 0);
        assert_eq!(lit(' ', 0..8, 0..8), 0);
    }
}
