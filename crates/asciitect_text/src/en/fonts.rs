//! English texts of the font screens.

use std::borrow::Cow;

use crate::FontsText;

/// `n` and the word, with an `s` unless there is exactly one.
fn counted(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

pub(crate) fn fonts(t: &FontsText) -> Cow<'static, str> {
    use FontsText as F;
    match t {
        F::DefaultFontName => "My font".into(),
        F::DocumentFont => "Document font".into(),
        F::Fonts => "Fonts".into(),
        F::MatchingNote => "Matching characters change throughout the drawing.\nUnmatched glyphs are kept and fitted to the new cell size.".into(),
        F::ApplyFont => "Apply font".into(),
        F::LacksCharacters { characters, cells } => format!(
            "This font lacks {} of the drawing ({}).",
            counted(*characters, "character"),
            counted(*cells, "cell")
        )
        .into(),
        F::AllCharactersPresent => "Every character of the drawing is in this font.".into(),
        F::ReplaceLacking => "Replace them with the closest characters".into(),
        F::BuiltInLibrary => "Built-in library".into(),
        F::CouldNotStartConversion { error } => {
            format!("Could not start font conversion: {error}").into()
        }
        F::FontFileUnreadable => "The font file could not be read to the end.".into(),
        F::ConversionUnfinished => "Font conversion could not finish.".into(),
        F::Cell => "Cell".into(),
        F::Pixels { value } => format!("{value} px").into(),
        F::PixelsSuffix => " px".into(),
        F::TypeSize => "Type size".into(),
        F::TypeSizePixels { value } => format!("{value:.2} px").into(),
        F::InkThreshold => "Ink threshold".into(),
        F::UpdatePreview => "Update preview".into(),
        F::UpdatePreviewHint => "Update the preview to apply these settings.".into(),
        F::ImportNote => "All supported printable characters are imported. Pixels outside the cell are clipped.".into(),
        F::ConvertingFont => "Converting font…".into(),
        F::ReadingFont => "Reading font…".into(),
        F::PreviewSummary {
            glyphs,
            width,
            height,
        } => format!("{glyphs} glyphs · {width} × {height} pixels").into(),
        F::CouldNotStartReading { error } => {
            format!("Could not start reading the font: {error}").into()
        }
        F::OpenFont => "Open font…".into(),
        F::ExportAsciifont => "Export .asciifont…".into(),
        F::LibraryRowSummary {
            width,
            height,
            glyphs,
        } => format!("{width} × {height} · {glyphs} glyphs").into(),
        F::YourFonts => "Your fonts".into(),
        F::NoneYet => "None yet.".into(),
        F::SaveDocumentFont => "Save document font".into(),
        F::AddToLibrary => "Add to library".into(),
        F::CouldNotReadLibrary { error } => {
            format!("Could not read the font library: {error}").into()
        }
        F::BadFontName => {
            "Use a short font name with letters, numbers, spaces, dashes or underscores.".into()
        }
        F::ChooseDifferentName => "Choose a different name for this font.".into(),
        F::FontNotInLibrary => "This font is no longer in the library.".into(),
        F::NoGlyph => "No glyph".into(),
        F::NoGlyphHint => "No glyph: paint backgrounds only".into(),
        F::GlyphName { label } => format!("Glyph {label}").into(),
        F::GlyphsHeading {
            count,
            width,
            height,
        } => format!("Glyphs · {count} · {width}×{height}").into(),
        F::GlyphWindowTitle => "Characters".into(),
        F::TabRecent => "Recent".into(),
        F::TabRecentNone => "No glyph used yet".into(),
        F::TabLetters => "Letters".into(),
        F::TabDigits => "Digits".into(),
        F::TabPunctuation => "Punctuation".into(),
        F::TabMath => "Math".into(),
        F::TabArrows => "Arrows".into(),
        F::TabLines => "Lines".into(),
        F::TabBlocks => "Blocks".into(),
        F::TabGeometric => "Geometric".into(),
        F::TabBraille => "Braille".into(),
        F::TabOther => "Other".into(),
        F::TabMine => "Mine".into(),
        F::TabAll => "All".into(),
        F::GlyphEditor => "Glyph editor".into(),
        F::NewGlyph => "New glyph".into(),
        F::SelectGlyph => "Select a glyph to edit its pixels.".into(),
        F::GlyphCode { ch } => format!("{ch} · U+{:04X}", *ch as u32).into(),
        F::GlyphUses { count } => format!("{count} uses").into(),
        F::EditsUpdate => "Edits update every use in the drawing.".into(),
        F::GlyphPixels => "Glyph pixels".into(),
        F::DrawErase => "Left: draw · Right: erase".into(),
        F::DuplicateGlyph => "Duplicate glyph".into(),
        F::DuplicateGlyphHint => {
            "Create an independent variant; the drawing keeps the original.".into()
        }
        F::CharacterOptional => "Character (optional)".into(),
        F::LeaveEmpty => "Leave empty for a drawing symbol without a keyboard character.".into(),
        F::CreateGlyph => "Create glyph".into(),
        F::UnusableCharacter => "Use one unassigned, printable character.".into(),
    }
}
