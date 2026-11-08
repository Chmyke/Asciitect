//! English texts of the bars.

use std::borrow::Cow;

use crate::BarText;

pub(crate) fn bars(t: &BarText) -> Cow<'static, str> {
    use BarText as B;
    match t {
        B::ErasesNothing => "Color alone erases nothing: turn on Glyph or Background".into(),
        B::WritesGlyphOnly => "Writes: Glyph only".into(),
        B::WritesColorOnly => "Writes: Color only".into(),
        B::WritesBackgroundOnly => "Writes: Background only".into(),
        B::WritesGlyphAndColor => "Writes: Glyph and Color".into(),
        B::WritesGlyphAndBackground => "Writes: Glyph and Background".into(),
        B::WritesColorAndBackground => "Writes: Color and Background".into(),
        B::FillEverywhereInFrame => "Fill: everywhere in this frame".into(),
        B::FillEverywhereInEveryFrame => "Fill: everywhere in every frame".into(),
        B::NothingToPaste => "Nothing to paste from this text".into(),
        B::CharactersNotInFont { count } => match count {
            1 => "1 character not in the font: left empty".into(),
            count => format!("{count} characters not in the font: left empty").into(),
        },
        B::CutTo { size } => format!("Cut to {size} × {size}").into(),
        B::CroppedUndoRestores { undo } => format!("Cropped · {undo} restores").into(),
        B::Grid => "Grid".into(),
        B::Transparency => "Transparency".into(),
        B::Typographer => "Typographer".into(),
        B::Animation => "Animation".into(),
        B::WhatTypographer => "glyphs, colors and fonts".into(),
        B::WhatAnimation => "the timeline, its layers and their effects".into(),
        B::WhatApplyPaste => "sets the floating paste down".into(),
        B::WhatCancelPaste => "drops the floating paste".into(),
        B::Untitled => "Untitled".into(),
    }
}
