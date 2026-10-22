//! English messages of the errors of the lower crates.

use std::borrow::Cow;

use crate::ErrorText;

pub(crate) fn errors(t: &ErrorText) -> Cow<'static, str> {
    use ErrorText as E;
    match t {
        E::BadCanvasSize { max } => format!("canvas must be 1 to {max} cells per side").into(),
        E::NoLayer => "a document needs at least one layer".into(),
        E::NoFrame => "a document needs at least one frame".into(),
        E::CelCount => "expected one cel per layer and frame".into(),
        E::TooManyCells {
            cells,
            limit,
            desktop_limit,
        } => format!(
            "too many cells: {}",
            over_the_limit(*cells, *limit, *desktop_limit)
        )
        .into(),
        E::CelSize => "a cel does not match the canvas size".into(),
        E::UnknownGlyph { id } => format!("unknown glyph {id}").into(),
        E::UnknownColor { id } => format!("unknown color {id}").into(),
        E::BadTag { index } => format!("tag {index} does not fit the frames").into(),
        E::BadMirror => "a mirror axis lies outside the canvas".into(),
        E::BadPicture => "a picture is at least 1 by 1 pixel and holds 4 bytes per pixel".into(),
        E::BadPlacement {
            max_width,
            max_offset,
        } => format!(
            "a reference needs an opacity of 0 to 100, a width of 1 to {max_width} \
             pixels and a position within {max_offset} pixels of the corner"
        )
        .into(),
        E::Outdated => "the drawing changed since the layer was computed".into(),
        E::BadCellSize { max } => format!("cell size must be 1 to {max} pixels per side").into(),
        E::BadBitmapSize => "glyph bitmap does not match the cell size".into(),
        E::DuplicateId { id } => format!("glyph {id} is defined twice").into(),
        E::IdExhausted => "no unused glyph identifier remains".into(),
        E::TooManyGlyphs { max } => format!("a font holds at most {max} glyphs").into(),
        E::UnusableCharacter => "use a printable character".into(),
        E::CharacterTaken { ch } => format!("another glyph already stands for {ch}").into(),
        E::NoSuchCel => "no such layer or frame".into(),
        E::OutOfBounds => "cell outside the canvas".into(),
        E::BadCanvas => "the canvas does not fit the document".into(),
        E::NoReference => "the drawing has no reference".into(),
        E::ColorInUse { id } => format!("color {id} is still in use").into(),
        E::TooManyCellsNotice {
            cells,
            limit,
            desktop_limit,
        } => format!(
            "Too many cells: {}",
            over_the_limit(*cells, *limit, *desktop_limit)
        )
        .into(),
        E::LayerLocked => "Layer locked: unlock it to type".into(),
        E::NoSuchFrame => "no such frame".into(),
        E::BadScale { max } => format!("scale must be 1 to {max}").into(),
        E::ExportTooLargeAtScaleOne => {
            "the image would be too large even at scale 1; use a smaller canvas or font".into()
        }
        E::ExportTooLarge => "the image would be too large; lower the scale".into(),
        E::EncodePng { message } => format!("PNG encoding failed: {message}").into(),
        E::ExportFinished => "the export already finished".into(),
        E::GifBadScale { max } => gif(format!("scale must be 1 to {max}")),
        E::GifTooLarge => gif("image too large; reduce the scale or canvas size"),
        E::GifTooManyColorsTransparent => gif(
            "too many colors for exact export: at most 255 opaque colors per image with transparency",
        ),
        E::GifTooManyColors => {
            gif("too many colors for exact export: at most 256 colors per image")
        }
        E::GifFileTooLarge => gif("file too large; reduce the scale or animation length"),
        E::GifOutOfMemory => gif("not enough memory; reduce the scale or canvas size"),
        E::GifPlaybackTooLarge => gif("file too large"),
        E::GifPlaybackSize => gif("image too large or empty"),
        E::GifNoImages => gif("animation has no images"),
        E::GifUnsupportedDisposal => gif("unsupported disposal in prepared animation"),
        E::GifOutsideCanvas => gif("frame outside canvas"),
        E::GifFinished => gif("export already finished"),
        E::GifCodec { message } => gif(message),
        E::GifInternal { what } => gif(*what),
        E::Overflow => "file too large".into(),
        E::ImportInvalidOptions {
            max_cell,
            max_pixel_height,
        } => format!(
            "Use cells from 1 to {max_cell} pixels, a finite pixel height above 0 and at most {max_pixel_height}, and a threshold from 1 to 255."
        )
        .into(),
        E::ImportFileTooLarge { mib } => {
            format!("Font file exceeds the {mib} MiB import limit.").into()
        }
        E::ImportInvalidFont => "This file is not a valid supported outline font.".into(),
        E::ImportNoCharacters => {
            "This font has no supported non-control Unicode characters.".into()
        }
        E::ImportTooManyGlyphs { limit } => {
            format!("Font exceeds the {limit} character import limit.").into()
        }
        E::ImportResourceLimit => "Font exceeds an import resource limit (64 Mi pixels, 1024 pixels per raster side, 8192 outline commands per glyph, 4 Mi commands in total, 32 Ki glyph parts walked per glyph, 16 Mi in total, 64 Ki charstring operations per glyph, 32 Mi in total, or 64 character maps). Try smaller cells or a smaller pixel height.".into(),
        E::ImportFinished => "This import already finished.".into(),
        E::NotAnImage => "This file is not a PNG, JPEG or GIF image.".into(),
        E::Unreadable { detail } => format!("The image could not be read: {detail}").into(),
        E::TooManyPixels { millions } => format!(
            "The image is too large: it has more than {millions} million pixels. Reduce it first."
        )
        .into(),
        E::ReferenceTooLarge { mib } => {
            format!("the reference image is larger than {mib} MiB").into()
        }
        E::TooManyFrames { max } => {
            format!("This GIF has too many images to convert (at most {max}).").into()
        }
        E::AnimationTooLarge => "This GIF is too large to convert.".into(),
        E::FormatLine { line, message } => format!("line {line}: {message}").into(),
        E::ConvertNoFrame => "The image holds no picture.".into(),
        E::ConvertFrameSize => "The image could not be read.".into(),
        E::ConvertEmptyGrid => "The drawing has no cells.".into(),
        E::ConvertTooLarge => "This drawing is too large to convert.".into(),
        E::RenderOutsideCanvas => "the rectangle reaches outside the canvas".into(),
        E::RenderEmpty => "the image would have no pixels".into(),
        E::RenderTooLarge => "the image would be too large".into(),
        E::RenderOutOfMemory => "not enough memory for the image".into(),
    }
}

/// A GIF message: the same prefix on each.
fn gif(rest: impl std::fmt::Display) -> Cow<'static, str> {
    format!("GIF: {rest}").into()
}

/// The end of the message that refuses a drawing of `cells` cells under `limit`, which the error
/// and the notice each start in their own way. `desktop_limit` is set where the desktop app
/// allows more, and the message says so.
fn over_the_limit(cells: u64, limit: u64, desktop_limit: Option<u64>) -> String {
    let hint = match desktop_limit {
        Some(desktop) => format!("; the desktop app allows {}", grouped(desktop)),
        None => String::new(),
    };
    format!(
        "{} is over the limit of {} (layers × frames × width × height){hint}",
        grouped(cells),
        grouped(limit)
    )
}

/// `number` with a comma between each group of three digits: `52,428,800`.
fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut text = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::grouped;

    #[test]
    fn numbers_are_grouped_by_thousands() {
        for (number, text) in [
            (0, "0"),
            (7, "7"),
            (999, "999"),
            (1_000, "1,000"),
            (20_000_000, "20,000,000"),
            (52_428_800, "52,428,800"),
            (u64::MAX, "18,446,744,073,709,551,615"),
        ] {
            assert_eq!(grouped(number), text);
        }
    }
}
