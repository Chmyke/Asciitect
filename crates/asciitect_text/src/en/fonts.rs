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
        F::ReservedNameSuffix => " font".into(),
        F::DocumentFont => "Document font".into(),
        F::Fonts => "Fonts".into(),
        F::MatchingNote => "Matching characters change throughout the drawing.\nUnmatched glyphs are kept and fitted to the new cell size.".into(),
        F::LacksCharacters { characters, cells } => format!(
            "This font lacks {} of the drawing ({}).",
            counted(*characters, "character"),
            counted(*cells, "cell")
        )
        .into(),
        F::AllCharactersPresent => "Every character of the drawing is in this font.".into(),
        F::ReplaceLacking => "Replace them with the closest characters".into(),
        F::CouldNotStartConversion { error } => {
            format!("Could not start font conversion: {error}").into()
        }
        F::FontFileUnreadable => "The font file could not be read to the end.".into(),
        F::ConversionUnfinished => "Font conversion could not finish.".into(),
        F::Cell => "Cell".into(),
        F::Pixels { value } => format!("{value} px").into(),
        F::PixelsSuffix => " px".into(),
        F::TypeSizePixels { value } => format!("{value:.2} px").into(),
        F::ImportNote => "All supported printable characters are imported. Pixels outside the cell are clipped.".into(),
        F::CouldNotStartReading { error } => {
            format!("Could not start reading the font: {error}").into()
        }
        F::ExportAsciifont => "Export .asciifont…".into(),
        F::LibraryRowSummary {
            width,
            height,
            glyphs,
        } => format!("{width}×{height} · {}", super::errors::grouped(*glyphs as u64)).into(),
        F::ThisDrawing => "This drawing".into(),
        F::BuiltIn => "Built-in".into(),
        F::Yours => "Yours".into(),
        F::NoneYetImport => "None yet. Import a font to keep it here.".into(),
        F::Import => "Import…".into(),
        F::WhatSheetZoomIn => "shows the sheet of glyphs bigger".into(),
        F::WhatSheetZoomOut => "shows the sheet of glyphs smaller".into(),
        F::WhatCloseGlyphWindow => "closes the characters".into(),
        F::WhatImport => "adds a font from a file".into(),
        F::WhatApplyFont => "keeps this font for the drawing".into(),
        F::WhatCancelFont => "gives the drawing its own font back".into(),
        F::WhatTryFont => "tries this font on the drawing".into(),
        F::WhatReplaceLacking => "the characters the font lacks become the closest it has".into(),
        F::WhatNewGlyph => "draws a glyph of your own for a character".into(),
        F::WhatDuplicateGlyph => "makes a variant of its own; the drawing keeps the original".into(),
        F::WhatDeleteFont => "deletes this font from your fonts".into(),
        F::WhatKeepFont => "keeps the font".into(),
        F::Converting => "Converting…".into(),
        F::FromFile { file } => format!("From {file}").into(),
        F::Size => "Size".into(),
        F::Ink => "Ink".into(),
        F::Rename => "Rename".into(),
        F::Delete => "Delete".into(),
        F::KeepInMyFonts => "Keep in my fonts".into(),
        F::RemoveFromList => "Remove from list".into(),
        F::ConfirmDelete { name } => format!(
            "Delete the font {name} from your fonts? Drawings that use it keep their copy."
        )
        .into(),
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
        F::TypeAGlyph => "Type a glyph".into(),
        F::NoGlyphForChar { c } => format!("No glyph for “{c}” in this font.").into(),
        F::GlyphName { label } => format!("Glyph {label}").into(),
        F::GlyphsHeading {
            tab,
            count,
            width,
            height,
        } => format!("{tab} · {count} · {width}×{height}").into(),
        F::SheetZoomIn => "Bigger glyphs".into(),
        F::SheetZoomOut => "Smaller glyphs".into(),
        F::GlyphWindowTitle => "Characters".into(),
        F::TabRecent => "Recent".into(),
        F::TabRecentNone => "No glyph used yet".into(),
        F::TabTip { name, count } => match count {
            1 => format!("{name}: 1 glyph").into(),
            count => format!("{name}: {count} glyphs").into(),
        },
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
