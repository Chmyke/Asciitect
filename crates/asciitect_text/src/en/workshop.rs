//! English texts of the conversion workshop.

use std::borrow::Cow;

use crate::WorkshopText;

pub(crate) fn workshop(t: &WorkshopText) -> Cow<'static, str> {
    use WorkshopText as T;
    match t {
        T::Title => "Convert image".into(),
        T::ClickHelp => "Click a cell to replace every cell of the same shade".into(),
        T::Converting { done, total } => format!("Converting\u{2026} {done} / {total}").into(),
        T::CellsShareShade { cells } => format!("{cells} cells share this shade").into(),
        T::ImageOf { shown, images } => format!("Image {shown} of {images}").into(),
        T::ResultLine { name, added } => format!(
            "Result: a new layer \u{201c}{name}\u{201d}, {added} colours added to the palette"
        )
        .into(),
        T::CompareHold => "Hold to compare with the image".into(),
        T::Seed => "Seed".into(),
        T::Shuffle => "Shuffle".into(),
        T::WhatApply => "writes the conversion into the drawing".into(),
        T::WhatCancel => "closes without converting".into(),
        T::WhatCompare => "shows the image while it is held".into(),
        T::WhatEditGlyphs => "the glyphs the conversion may use".into(),
        T::WhatShuffle => "tries other settings at random".into(),
        T::WhatShape => "glyphs that follow the shapes".into(),
        T::WhatDensity => "glyphs as dark as the image".into(),
        T::WhatEdges => "lines along the edges".into(),
        T::WhatBlocks => "block glyphs, like pixels".into(),
        T::WhatDrawingPalette => "the colors of the drawing".into(),
        T::WhatFromImage => "colors taken from the image".into(),
        T::WhatLock => "keeps this section as it is when shuffling".into(),
        T::WhatBan => "the conversion never uses this glyph".into(),
        T::WhatFavourite => "the conversion prefers this glyph".into(),
        T::LockSection { section } => format!("Lock {section}").into(),
        T::NoBlocks => "This font has no block glyphs.".into(),
        T::EditGlyphs => "Edit\u{2026}".into(),
        T::SectionMethod => "METHOD".into(),
        T::SectionSize => "SIZE".into(),
        T::SectionImage => "IMAGE".into(),
        T::SectionGlyphs => "GLYPHS".into(),
        T::SectionColours => "COLOURS".into(),
        T::SectionDither => "DITHER".into(),
        T::MethodShape => "Shape".into(),
        T::MethodDensity => "Density".into(),
        T::MethodEdges => "Edges".into(),
        T::MethodBlocks => "Blocks".into(),
        T::EdgeThreshold => "Edge threshold".into(),
        T::Brightness => "Brightness".into(),
        T::Contrast => "Contrast".into(),
        T::Gamma => "Gamma".into(),
        T::Sharpen => "Sharpen".into(),
        T::DetailTexture => "Detail \u{2194} Texture".into(),
        T::Count => "Count".into(),
        T::Dither => "Dither".into(),
        T::Variants => "Variants".into(),
        T::DrawingPalette => "Drawing palette".into(),
        T::FromImage => "From image".into(),
        T::SizeLine {
            cols,
            rows,
            square,
            cell_w,
            cell_h,
        } => {
            let pitch = if *square { "square" } else { "native" };
            format!("{cols} \u{d7} {rows} cells \u{b7} pitch {pitch} {cell_w}\u{d7}{cell_h}").into()
        }
        T::GlyphAllowed => "allowed".into(),
        T::GlyphBanned => "banned".into(),
        T::GlyphFavourite => "favourite".into(),
        T::GlyphInRamp => "in the ramp".into(),
        T::GlyphOutOfRamp => "out of the ramp".into(),
        T::GlyphsInRamp { count } => format!("{count} glyphs in the ramp").into(),
        T::GlyphsSummary {
            allowed,
            banned,
            favourite,
        } => {
            format!("{allowed} allowed \u{b7} {banned} banned \u{b7} {favourite} favourite").into()
        }
        T::SelectedShade => "SELECTED SHADE".into(),
        T::GlyphBestMatches => "GLYPH \u{b7} BEST MATCHES FIRST".into(),
        T::ForegroundNearby => "FOREGROUND \u{b7} NEARBY COLOURS".into(),
        T::BackgroundNearby => "BACKGROUND \u{b7} NEARBY COLOURS".into(),
        T::Replacements => "REPLACEMENTS".into(),
        T::RulesNote => "Each one undoes on its own. They stay valid when sliders move.".into(),
        T::ShadeOn { glyph, background } => {
            format!("\u{201c}{glyph}\u{201d} on #{background}").into()
        }
        T::ShadeInk { ink, cells } => format!("ink #{ink} \u{b7} {cells} cells").into(),
        T::Empty => "Empty".into(),
        T::GlyphTile { glyph, current } => {
            let state = if *current { "current" } else { "replace" };
            format!("Glyph {glyph} \u{b7} {state}").into()
        }
        T::Swatch {
            background,
            hex,
            current,
        } => {
            let side = if *background { "Background" } else { "Ink" };
            let current = if *current { " \u{b7} current" } else { "" };
            format!("{side} #{hex}{current}").into()
        }
        T::BanGlyph => "Ban glyph".into(),
        T::FavouriteGlyph => "Favourite glyph".into(),
        T::RuleCells { cells } => format!("{cells} cells").into(),
        T::RemoveRule { place } => format!("Remove rule {place}").into(),
        T::PastedImage => "Pasted image".into(),
        T::TooLarge { most } => {
            format!("This drawing is too large to convert (at most {most} cells at this pitch).")
                .into()
        }
        T::CouldNotStart { error } => format!("Could not start the conversion: {error}").into(),
        T::ConversionLost => "The conversion stopped unexpectedly.".into(),
    }
}
