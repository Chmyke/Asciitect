//! The texts of the workshop that carry values or choose their form: they read as they did when
//! the screens spelled them out.

use super::*;

#[test]
fn the_size_line_names_the_pitch() {
    let line = |square| {
        WorkshopText::SizeLine {
            cols: 80,
            rows: 25,
            square,
            cell_w: 8,
            cell_h: 16,
        }
        .to_string()
    };
    assert_eq!(
        line(false),
        "80 \u{d7} 25 cells \u{b7} pitch native 8\u{d7}16"
    );
    assert_eq!(
        line(true),
        "80 \u{d7} 25 cells \u{b7} pitch square 8\u{d7}16"
    );
}

#[test]
fn a_swatch_says_its_side_and_whether_it_is_the_current_colour() {
    let swatch = |background, current| {
        WorkshopText::Swatch {
            background,
            hex: "ff00aa".into(),
            current,
        }
        .to_string()
    };
    assert_eq!(swatch(false, false), "Ink #ff00aa");
    assert_eq!(swatch(true, false), "Background #ff00aa");
    assert_eq!(swatch(false, true), "Ink #ff00aa \u{b7} current");
}

#[test]
fn a_glyph_tile_says_whether_it_is_the_current_glyph() {
    let tile = |current| {
        WorkshopText::GlyphTile {
            glyph: "#".into(),
            current,
        }
        .to_string()
    };
    assert_eq!(tile(true), "Glyph # \u{b7} current");
    assert_eq!(tile(false), "Glyph # \u{b7} replace");
}

#[test]
fn the_progress_and_the_choice_of_image_keep_their_numbers() {
    assert_eq!(
        WorkshopText::Converting { done: 3, total: 10 }.to_string(),
        "Converting\u{2026} 3 / 10"
    );
    assert_eq!(
        WorkshopText::ImageOf {
            shown: 2,
            images: 5
        }
        .to_string(),
        "Image 2 of 5"
    );
}

#[test]
fn the_result_line_quotes_the_layer() {
    assert_eq!(
        WorkshopText::ResultLine {
            name: "Photo".into(),
            added: 12
        }
        .to_string(),
        "Result: a new layer \u{201c}Photo\u{201d}, 12 colours added to the palette"
    );
}

#[test]
fn the_glyph_summaries_count_and_separate() {
    assert_eq!(
        WorkshopText::GlyphsSummary {
            allowed: 90,
            banned: 3,
            favourite: 2
        }
        .to_string(),
        "90 allowed \u{b7} 3 banned \u{b7} 2 favourite"
    );
    assert_eq!(
        WorkshopText::GlyphsInRamp { count: 7 }.to_string(),
        "7 glyphs in the ramp"
    );
}

#[test]
fn the_shade_zones_and_the_refusals_carry_their_values() {
    assert_eq!(
        WorkshopText::ShadeOn {
            glyph: "a".into(),
            background: "000000".into()
        }
        .to_string(),
        "\u{201c}a\u{201d} on #000000"
    );
    assert_eq!(
        WorkshopText::ShadeInk {
            ink: "ffffff".into(),
            cells: 4
        }
        .to_string(),
        "ink #ffffff \u{b7} 4 cells"
    );
    assert_eq!(
        WorkshopText::TooLarge { most: 1000 }.to_string(),
        "This drawing is too large to convert (at most 1000 cells at this pitch)."
    );
    assert_eq!(
        WorkshopText::CouldNotStart {
            error: "no thread".into()
        }
        .to_string(),
        "Could not start the conversion: no thread"
    );
    assert_eq!(
        WorkshopText::RemoveRule { place: 2 }.to_string(),
        "Remove rule 2"
    );
    assert_eq!(
        WorkshopText::LockSection {
            section: Box::new(WorkshopText::SectionMethod)
        }
        .to_string(),
        "Lock METHOD"
    );
}
