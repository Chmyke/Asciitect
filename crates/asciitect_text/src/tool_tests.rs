//! The texts of the canvas and its tools that carry values or choose their form: they read as
//! they did when the screens spelled them out.

use super::*;

#[test]
fn the_swatch_banner_is_singular_for_one_cell_and_plural_otherwise() {
    let banner = |count| ToolText::EditBannerUsage { count }.to_string();
    assert_eq!(
        banner(1),
        "Editing swatch: every cell using it changes \u{b7} 1 cell uses this swatch"
    );
    assert_eq!(
        banner(7),
        "Editing swatch: every cell using it changes \u{b7} 7 cells use this swatch"
    );
    assert!(banner(2).starts_with(&ToolText::EditBanner.to_string()));
}

#[test]
fn a_swatch_is_named_by_its_number_and_tipped_with_its_code() {
    assert_eq!(ToolText::SwatchName { id: 12 }.to_string(), "Color 12");
    assert_eq!(
        ToolText::SwatchTip {
            hex: "FF8800".into()
        }
        .to_string(),
        "#FF8800 \u{b7} click: paint the active color \u{b7} right-click: background \u{b7} \
         double-click: edit"
    );
    assert_eq!(
        ToolText::WellTip {
            name: "Glyph color".into()
        }
        .to_string(),
        "Glyph color: the palette paints it"
    );
}

#[test]
fn sizes_read_with_the_multiplication_sign() {
    assert_eq!(
        ToolText::SizeLabel { cols: 80, rows: 25 }.to_string(),
        "80 \u{d7} 25"
    );
    assert_eq!(
        ToolText::EachCell { w: 8, h: 16 }.to_string(),
        "Each cell: 8 \u{d7} 16 pixels"
    );
    assert_eq!(
        ToolText::EachCellSquare {
            w: 16,
            h: 16,
            glyph_w: 8,
            glyph_h: 16
        }
        .to_string(),
        "Each cell: 16 \u{d7} 16 pixels (glyphs stay 8 \u{d7} 16, centered)"
    );
    assert_eq!(
        ToolText::ImageReduced {
            width: 8192,
            height: 9
        }
        .to_string(),
        "The image was reduced to 8192 \u{d7} 9 to fit in the drawing file."
    );
}

#[test]
fn the_reading_line_names_both_colors_or_says_transparent() {
    assert_eq!(
        ToolText::ColorsReadout {
            glyph: "FFD166".into(),
            background: Some("7A1F2B".into())
        }
        .to_string(),
        "Glyph #FFD166 \u{b7} Background #7A1F2B"
    );
    assert_eq!(
        ToolText::ColorsReadout {
            glyph: "FFD166".into(),
            background: None
        }
        .to_string(),
        "Glyph #FFD166 \u{b7} Background transparent"
    );
}

#[test]
fn the_size_bar_reads_its_sizes_and_its_limits() {
    assert_eq!(
        ToolText::SizePixels { w: 640, h: 400 }.to_string(),
        "\u{b7} 640 \u{d7} 400 px"
    );
    assert_eq!(
        ToolText::SizeAtMost { max: 1024 }.to_string(),
        "Already at the largest size, 1024 cells"
    );
    assert_eq!(
        ToolText::SizeAtLimit { limit: 50_000_000 }.to_string(),
        "No room to add: the drawing is at its limit of 50,000,000 cells \
         (layers \u{d7} frames \u{d7} columns \u{d7} rows)"
    );
    assert_eq!(ToolText::SizeTimes.to_string(), "\u{d7}");
}
