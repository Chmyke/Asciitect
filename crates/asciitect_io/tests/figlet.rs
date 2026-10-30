//! FIGlet and TOIlet fonts: the reader, the horizontal layout, the bundled fonts and their
//! credits.
//!
//! The renders of `figlet/hand/` were written by hand, following the code of figlet 2.2.5
//! (`smushamt`, `smushem`, `addchar`), because neither `figlet` nor `toilet` is installed here;
//! they are never rewritten by a test. The renders of `figlet/first/` are the first renders of
//! this code, kept to catch a change: regenerate them with ASCIITECT_BLESS=1 (exactly "1") after
//! an intended change, and read the difference.

use std::path::PathBuf;

use asciitect_io::figlet::{self, FigError, FigFont};
use asciitect_text::ErrorText;

// ---------------------------------------------------------------------------------------------
// Small fonts written for the test.

/// The 102 characters every font holds, in the order of the file.
fn required() -> Vec<char> {
    let mut chars: Vec<char> = (32u8..=126).map(char::from).collect();
    chars.extend(['Ä', 'Ö', 'Ü', 'ä', 'ö', 'ü', 'ß']);
    chars
}

/// The rows of one character, each closed by `@` and the last by `@@`.
fn glyph_lines(rows: &[&str]) -> String {
    let mut out = String::new();
    for (i, row) in rows.iter().enumerate() {
        out.push_str(row);
        out.push_str(if i + 1 == rows.len() { "@@\n" } else { "@\n" });
    }
    out
}

/// A font file of `height` rows with the full layout `full` (left to right, or right to left
/// when `rtl`): the characters of `glyphs` as drawn, every other one empty.
fn font_text(height: usize, full: u32, rtl: bool, glyphs: &[(char, &[&str])]) -> String {
    let dir = u8::from(rtl);
    let mut text = format!("flf2a$ {height} {height} 10 0 1 {dir} {full} 0\ncomment\n");
    let empty: Vec<&str> = vec![""; height];
    for ch in required() {
        let rows = glyphs
            .iter()
            .find(|(c, _)| *c == ch)
            .map_or(&empty[..], |(_, rows)| rows);
        text.push_str(&glyph_lines(rows));
    }
    text
}

fn font(full: u32, glyphs: &[(char, &[&str])]) -> FigFont {
    FigFont::parse(font_text(1, full, false, glyphs).as_bytes()).unwrap()
}

/// `a` then `b` set in one line of a font of one row.
fn pair(full: u32, a: &str, b: &str) -> String {
    let font = font(full, &[('a', &[a]), ('b', &[b])]);
    let rows = figlet::render(&font, "ab");
    assert_eq!(rows.len(), 1);
    rows[0].clone()
}

const SMUSH: u32 = 128;
const KERN: u32 = 64;

// ---------------------------------------------------------------------------------------------
// Layout modes and smushing rules.

#[test]
fn full_width_sets_the_characters_side_by_side() {
    assert_eq!(pair(0, "x ", " y"), "x  y");
}

#[test]
fn fitting_moves_the_characters_until_they_touch() {
    assert_eq!(pair(KERN, "x ", " y"), "xy");
    assert_eq!(pair(KERN, " |", "| "), "|| ");
}

#[test]
fn rule_one_smushes_equal_characters() {
    assert_eq!(pair(SMUSH | 1, " |", "| "), "| ");
    // Without the rule the two bars only touch.
    assert_eq!(pair(SMUSH | 2, " |", "| "), "|| ");
}

#[test]
fn rule_two_lets_an_underscore_give_way() {
    assert_eq!(pair(SMUSH | 2, " _", "| "), "| ");
    assert_eq!(pair(SMUSH | 2, " /", "_ "), "/ ");
    assert_eq!(pair(SMUSH | 1, " _", "| "), "_| ");
}

#[test]
fn rule_three_keeps_the_later_class_of_the_hierarchy() {
    assert_eq!(pair(SMUSH | 4, " |", "/ "), "/ ");
    assert_eq!(pair(SMUSH | 4, " /", "| "), "/ ");
    assert_eq!(pair(SMUSH | 4, " /", "[ "), "[ ");
    assert_eq!(pair(SMUSH | 4, " ]", "{ "), "{ ");
    assert_eq!(pair(SMUSH | 4, " <", "} "), "< ");
    assert_eq!(pair(SMUSH | 4, " (", "> "), "> ");
    // One class does not smush with itself.
    assert_eq!(pair(SMUSH | 4, " /", "\\ "), "/\\ ");
}

#[test]
fn rule_four_turns_opposite_brackets_into_a_bar() {
    assert_eq!(pair(SMUSH | 8, " [", "] "), "| ");
    assert_eq!(pair(SMUSH | 8, " }", "{ "), "| ");
    assert_eq!(pair(SMUSH | 8, " )", "( "), "| ");
    assert_eq!(pair(SMUSH | 8, " (", "] "), "(] ");
}

#[test]
fn rule_five_makes_the_big_x() {
    assert_eq!(pair(SMUSH | 16, " /", "\\ "), "| ");
    assert_eq!(pair(SMUSH | 16, " \\", "/ "), "Y ");
    assert_eq!(pair(SMUSH | 16, " >", "< "), "X ");
    assert_eq!(pair(SMUSH | 16, " <", "> "), "<> ");
}

#[test]
fn rule_six_smushes_two_hardblanks_and_only_rule_six_does() {
    // The hardblank shows as a space: two columns once smushed, three when they only touch.
    assert_eq!(pair(SMUSH | 32, " $", "$ "), "  ");
    assert_eq!(pair(SMUSH | 1, " $", "$ "), "   ");
    assert_eq!(pair(SMUSH | (63 & !32), " $", "| "), " | ");
    assert_eq!(pair(SMUSH | (63 & !32), " |", "$ "), "|  ");
}

#[test]
fn universal_smushing_lets_the_later_character_win_over_the_earlier() {
    assert_eq!(pair(SMUSH, " x", "y "), "y ");
    // A hardblank always gives way to a visible character.
    assert_eq!(pair(SMUSH, " $", "y "), "y ");
    assert_eq!(pair(SMUSH, " x", "$ "), "x ");
}

#[test]
fn a_character_one_column_wide_never_smushes() {
    assert_eq!(pair(SMUSH, "x", "y "), "xy ");
    assert_eq!(pair(SMUSH, " x", "y"), "xy");
}

#[test]
fn the_leading_blank_columns_of_a_line_are_dropped() {
    let font = font(SMUSH | 15, &[('a', &["  x"])]);
    assert_eq!(figlet::render(&font, "a"), ["x"]);
    let full = font_text(1, 0, false, &[('a', &["  x"])]);
    let full = FigFont::parse(full.as_bytes()).unwrap();
    assert_eq!(figlet::render(&full, "a"), ["  x"]);
}

#[test]
fn right_to_left_sets_the_later_characters_on_the_left() {
    let text = font_text(1, 0, true, &[('a', &["a"]), ('b', &["bb"])]);
    let font = FigFont::parse(text.as_bytes()).unwrap();
    assert!(font.right_to_left());
    assert_eq!(figlet::render(&font, "ab"), ["bba"]);
    let text = font_text(1, SMUSH, true, &[('a', &[" x"]), ('b', &["y "])]);
    let font = FigFont::parse(text.as_bytes()).unwrap();
    // `a` comes later in the text, so it is drawn on the left and wins the shared column.
    assert_eq!(figlet::render(&font, "ba"), [" x "]);
    assert_eq!(figlet::render(&font, "ab"), ["yx"]);
}

#[test]
fn a_character_the_font_lacks_is_skipped() {
    let font = font(0, &[('a', &["a"]), ('b', &["b"])]);
    assert_eq!(figlet::render(&font, "a\u{263a}b"), ["ab"]);
    assert_eq!(figlet::render(&font, "a\tb"), figlet::render(&font, "a b"));
    assert!(figlet::render(&font, "").is_empty());
}

#[test]
fn lines_of_text_are_stacked() {
    let text = font_text(2, 0, false, &[('a', &["a1", "a2"]), ('b', &["b1", "b2"])]);
    let font = FigFont::parse(text.as_bytes()).unwrap();
    assert_eq!(figlet::render(&font, "a\nb"), ["a1", "a2", "b1", "b2"]);
    assert_eq!(figlet::render(&font, "a\r\nb"), ["a1", "a2", "b1", "b2"]);
    // A last empty line adds nothing; an empty line between two adds empty rows.
    assert_eq!(figlet::render(&font, "a\n"), ["a1", "a2"]);
    assert_eq!(
        figlet::render(&font, "a\n\nb"),
        ["a1", "a2", "", "", "b1", "b2"]
    );
}

// ---------------------------------------------------------------------------------------------
// Reading.

#[test]
fn the_header_is_read() {
    let font = FigFont::parse(font_text(3, SMUSH | 15, false, &[]).as_bytes()).unwrap();
    assert_eq!(font.height(), 3);
    assert_eq!(font.baseline(), 3);
    assert_eq!(font.hardblank(), '$');
    assert!(!font.right_to_left());
}

#[test]
fn the_old_layout_stands_in_for_a_missing_full_layout() {
    let glyphs = |old: i32| {
        let mut text = format!("flf2a$ 1 1 10 {old} 0\n");
        for ch in required() {
            let row = match ch {
                'a' => " |",
                'b' => "| ",
                _ => "",
            };
            text.push_str(&glyph_lines(&[row]));
        }
        FigFont::parse(text.as_bytes()).unwrap()
    };
    assert_eq!(figlet::render(&glyphs(-1), "ab"), [" || "]);
    assert_eq!(figlet::render(&glyphs(0), "ab"), ["|| "]);
    assert_eq!(figlet::render(&glyphs(1), "ab"), ["| "]);
}

#[test]
fn coded_characters_are_read_in_decimal_octal_and_hexadecimal() {
    let mut text = font_text(1, 0, false, &[]);
    text.push_str("0x263A  WHITE SMILING FACE\n:)@@\n");
    text.push_str("0101 octal for A\nAA@@\n");
    text.push_str("233 e acute\nee@@\n");
    text.push_str("-2 never typed\nzz@@\n");
    text.push_str("\n\n");
    let font = FigFont::parse(text.as_bytes()).unwrap();
    assert_eq!(figlet::render(&font, "\u{263a}A\u{e9}"), [":)AAee"]);
}

#[test]
fn the_end_mark_is_the_last_character_and_trailing_spaces_go() {
    let mut text = String::from("flf2a$ 1 1 10 0 0 0 0 0\n");
    for ch in required() {
        text.push_str(if ch == 'a' { "a b##  \r\n" } else { "#\n" });
    }
    let font = FigFont::parse(text.as_bytes()).unwrap();
    assert_eq!(figlet::render(&font, "a"), ["a b"]);
}

#[test]
fn a_toilet_font_is_read_as_utf8_and_a_figlet_font_as_latin1_when_not_utf8() {
    let tlf = font_text(1, 0, false, &[('a', &["░█"])]).replacen("flf2a", "tlf2a", 1);
    let font = FigFont::parse(tlf.as_bytes()).unwrap();
    assert_eq!(figlet::render(&font, "a"), ["░█"]);
    let mut latin1 = font_text(1, 0, false, &[('a', &["X"])]).into_bytes();
    let at = latin1.iter().position(|&b| b == b'X').unwrap();
    latin1[at] = 0xbd;
    let font = FigFont::parse(&latin1).unwrap();
    assert_eq!(figlet::render(&font, "a"), ["\u{bd}"]);
}

#[test]
fn files_that_are_not_figlet_fonts_are_refused() {
    assert_eq!(FigFont::parse(b"hello"), Err(FigError::NotFont));
    assert_eq!(FigFont::parse(b""), Err(FigError::NotFont));
    assert_eq!(FigFont::parse(b"PK\x03\x04rest"), Err(FigError::Compressed));
    let mut tlf = font_text(1, 0, false, &[])
        .replacen("flf2a", "tlf2a", 1)
        .into_bytes();
    tlf.push(0xff);
    assert_eq!(FigFont::parse(&tlf), Err(FigError::NotUtf8));
}

#[test]
fn a_bad_header_is_refused() {
    for header in [
        "flf2a",
        "flf2a$",
        "flf2a$ 0 0 10 0 0",
        "flf2a$ -3 1 10 0 0",
        "flf2a$ x 1 10 0 0",
        "flf2a$ 1 1 10 0",
        "flf2a$ 1 2 10 0 0",
        "flf2a$ 1 1 10 64 0",
        "flf2a$ 1 1 10 -2 0",
        "flf2a$ 1 1 10 0 -1",
        "flf2a$ 1 1 10 0 0 2",
        "flf2a$ 1 1 10 0 0 0 32768",
        "flf2a$ 1 1 10 0 0 0 x",
    ] {
        let text = format!("{header}\n{}", "@@\n".repeat(102));
        assert_eq!(
            FigFont::parse(text.as_bytes()),
            Err(FigError::BadHeader),
            "{header}"
        );
    }
}

#[test]
fn a_file_cut_short_is_refused() {
    let text = font_text(2, 0, false, &[]);
    let lines: Vec<&str> = text.lines().collect();
    // Header, one comment, then 102 characters of two rows: cut after the 101st.
    let cut = lines[..2 + 101 * 2].join("\n");
    assert_eq!(
        FigFont::parse(cut.as_bytes()),
        Err(FigError::EndsEarly { line: 205 })
    );
    let cut = lines[..1].join("\n");
    assert_eq!(
        FigFont::parse(cut.as_bytes()),
        Err(FigError::EndsEarly { line: 2 })
    );
    let mut coded = text.clone();
    coded.push_str("300 one row only\nx@\n");
    assert_eq!(
        FigFont::parse(coded.as_bytes()),
        Err(FigError::EndsEarly { line: 209 })
    );
}

#[test]
fn every_prefix_of_a_real_font_is_read_without_panicking() {
    let standard = figlet::bundled()[0].bytes;
    for len in (0..standard.len()).step_by(7) {
        // Accepted or refused, but never a panic.
        let _ = FigFont::parse(&standard[..len]);
    }
    // Standard: a header, 15 comment lines, 102 characters of 6 rows. Any prefix that stops
    // before the last row of the last of them lacks a row.
    let last_row = 1 + 15 + 102 * 6 - 1;
    let starts: Vec<usize> = std::iter::once(0)
        .chain(
            standard
                .iter()
                .enumerate()
                .filter(|(_, b)| **b == b'\n')
                .map(|(at, _)| at + 1),
        )
        .collect();
    for len in 0..starts[last_row] {
        assert!(FigFont::parse(&standard[..len]).is_err(), "{len}");
    }
}

#[test]
fn a_row_without_an_end_mark_is_refused() {
    let mut text = String::from("flf2a$ 1 1 10 0 0\n");
    for ch in required() {
        text.push_str(if ch == 'b' { "   \n" } else { "@@\n" });
    }
    assert_eq!(
        FigFont::parse(text.as_bytes()),
        Err(FigError::NoEndMark { line: 68 })
    );
}

#[test]
fn a_bad_character_code_is_refused() {
    for (tag, text) in [
        ("0xZZ name", "0xZZ"),
        ("-1 forbidden", "-1"),
        ("0xD800 surrogate", "0xD800"),
        ("0x110000 too far", "0x110000"),
        ("99999999999999999999", "99999999999999999999"),
        ("12a", "12a"),
        ("089", "089"),
    ] {
        let mut file = font_text(1, 0, false, &[]);
        file.push_str(&format!("{tag}\nx@@\n"));
        assert_eq!(
            FigFont::parse(file.as_bytes()),
            Err(FigError::BadCode {
                line: 105,
                text: text.into()
            }),
            "{tag}"
        );
    }
    let mut file = font_text(1, 0, false, &[]);
    file.push_str("\n300 after a blank line\nx@@\n");
    assert!(matches!(
        FigFont::parse(file.as_bytes()),
        Err(FigError::BadCode { line: 105, .. })
    ));
}

#[test]
fn every_error_has_a_message() {
    assert_eq!(FigError::NotFont.text(), ErrorText::FigNotFont);
    assert_eq!(FigError::Compressed.text(), ErrorText::FigCompressed);
    assert_eq!(FigError::NotUtf8.text(), ErrorText::FigNotUtf8);
    assert_eq!(
        FigError::BadHeader.text(),
        ErrorText::FormatLine {
            line: 1,
            message: Box::new(ErrorText::FigBadHeader)
        }
    );
    assert_eq!(
        FigError::EndsEarly { line: 9 }.text(),
        ErrorText::FormatLine {
            line: 9,
            message: Box::new(ErrorText::FileUnexpectedEnd)
        }
    );
    assert_eq!(
        FigError::NoEndMark { line: 4 }.text(),
        ErrorText::FormatLine {
            line: 4,
            message: Box::new(ErrorText::FigNoEndMark)
        }
    );
    assert_eq!(
        FigError::BadCode {
            line: 7,
            text: "0xZZ".into()
        }
        .to_string(),
        "line 7: `0xZZ` is not a valid character code"
    );
}

// ---------------------------------------------------------------------------------------------
// The bundled fonts.

const ORDER: [&str; 18] = [
    "Standard",
    "Big",
    "Slant",
    "Small",
    "Block",
    "Banner",
    "Lean",
    "Shadow",
    "Small Slant",
    "Small Shadow",
    "Script",
    "Small Script",
    "Mini",
    "Bubble",
    "Digital",
    "Future",
    "Pagga",
    "Small Block",
];

#[test]
fn the_eighteen_fonts_are_listed_in_order_and_all_read() {
    let names: Vec<&str> = figlet::bundled().iter().map(|font| font.name).collect();
    assert_eq!(names, ORDER);
    for entry in figlet::bundled() {
        let font =
            FigFont::parse(entry.bytes).unwrap_or_else(|error| panic!("{}: {error}", entry.name));
        // The height of the header, read back from the first line of the file.
        let first_line = entry.bytes.split(|b| *b == b'\n').next().unwrap();
        let header = std::str::from_utf8(first_line).unwrap();
        let height: usize = header
            .split_whitespace()
            .nth(1)
            .and_then(|field| field.parse().ok())
            .unwrap();
        assert_eq!(font.height(), height, "{}", entry.name);
        assert_eq!(entry.font().height(), height);
        for ch in 'A'..='Z' {
            assert!(font.has(ch), "{} lacks {ch}", entry.name);
        }
    }
    let standard = figlet::bundled()[0].font();
    assert_eq!((standard.height(), standard.baseline()), (6, 5));
    assert_eq!(standard.hardblank(), '$');
    let future = figlet::bundled()[15].font();
    // Future and Bubble take DEL as their hardblank.
    assert_eq!(future.hardblank(), '\u{7f}');
}

fn reference_dir(kind: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/figlet")
        .join(kind)
}

fn reference_name(file: &str, word: &str) -> String {
    let stem = file.split('.').next().unwrap();
    format!("{stem}-{word}.txt")
}

fn as_file(rows: &[String]) -> String {
    rows.iter().map(|row| format!("{row}\n")).collect()
}

/// The fonts whose renders were written by hand: two that smush by rules and one that smushes
/// universally (Mini).
const BY_HAND: [&str; 3] = ["standard.flf", "slant.flf", "mini.flf"];

#[test]
fn hello_and_asciitect_match_the_renders_written_by_hand() {
    for file in BY_HAND {
        let entry = figlet::bundled().iter().find(|e| e.file == file).unwrap();
        let font = entry.font();
        for word in ["Hello", "Asciitect"] {
            let path = reference_dir("hand").join(reference_name(file, word));
            let expected = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            assert_eq!(
                as_file(&figlet::render(&font, word)),
                expected,
                "{file} {word}"
            );
        }
    }
}

#[test]
fn hello_and_asciitect_match_the_first_renders_of_the_other_fonts() {
    let bless = std::env::var("ASCIITECT_BLESS").is_ok_and(|value| value == "1");
    for entry in figlet::bundled() {
        if BY_HAND.contains(&entry.file) {
            continue;
        }
        let font = entry.font();
        for word in ["Hello", "Asciitect"] {
            let path = reference_dir("first").join(reference_name(entry.file, word));
            let got = as_file(&figlet::render(&font, word));
            if bless {
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(&path, &got).unwrap();
            }
            let expected = std::fs::read_to_string(&path)
                .unwrap_or_else(|_| panic!("no reference render: run once with ASCIITECT_BLESS=1"));
            assert_eq!(got, expected, "{} {word}", entry.file);
            assert!(got.lines().count() == font.height(), "{}", entry.file);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Credits.

const CREDITS: &str = include_str!("../assets/CREDITS.md");
const NOTICES: &str = include_str!("../assets/library/NOTICES.txt");

#[test]
fn every_bundled_font_has_its_credit_line_and_the_bytes_of_its_source() {
    for entry in figlet::bundled() {
        let tag = format!("`{}`", entry.file);
        let lines: Vec<&str> = CREDITS.lines().filter(|line| line.contains(&tag)).collect();
        assert_eq!(lines.len(), 1, "{}: one credit line", entry.file);
        let line = lines[0];
        assert!(line.contains(entry.name), "{line}");
        assert!(
            line.contains(&sha256_hex(entry.bytes)),
            "{}: hash",
            entry.file
        );
        let url = if entry.file.ends_with(".tlf") {
            format!(
                "https://raw.githubusercontent.com/cacalabs/toilet/master/fonts/{}",
                entry.file
            )
        } else {
            format!(
                "https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/{}",
                entry.file
            )
        };
        assert!(line.contains(&url), "{line}");
        let licence = if entry.file.ends_with(".tlf") {
            "WTFPL"
        } else {
            "BSD-3-Clause"
        };
        assert!(line.contains(licence), "{line}");
        assert!(NOTICES.contains(entry.credit), "{}", entry.credit);
        assert!(entry.credit.contains(entry.name), "{}", entry.credit);
    }
}

#[test]
fn the_notices_carry_the_figlet_licence_and_the_wtfpl() {
    for line in [
        "Copyright (C) 1991, 1993, 1994 Glenn Chappell and Ian Chai",
        "Copyright (C) 2011 Claudio Matsuoka",
        "2. Redistributions in binary form must reproduce the above copyright",
        "USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.",
        "Version 2, December 2004",
        "Copyright (C) 2004 Sam Hocevar <sam@hocevar.net>",
    ] {
        assert!(NOTICES.contains(line), "{line}");
        assert!(CREDITS.contains(line), "{line}");
    }
}

#[test]
fn the_sha256_of_this_test_is_the_standard_one() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(&[b'a'; 1000]),
        "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3"
    );
}

/// SHA-256 (FIPS 180-4), written out so the test needs no new crate.
fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for block in message.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, value) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(value);
        }
    }
    h.iter().map(|word| format!("{word:08x}")).collect()
}
