//! The error texts are the ones the lower crates wrote before the table existed.

use super::*;

const TIMES: &str = "layers × frames × width × height";

fn cases() -> Vec<(ErrorText, String)> {
    use ErrorText as E;
    vec![
        (
            E::BadCanvasSize { max: 1024 },
            "canvas must be 1 to 1024 cells per side".into(),
        ),
        (E::NoLayer, "a document needs at least one layer".into()),
        (E::NoFrame, "a document needs at least one frame".into()),
        (E::CelCount, "expected one cel per layer and frame".into()),
        (
            E::TooManyCells {
                cells: 52_428_800,
                limit: 50_000_000,
                desktop_limit: None,
            },
            format!("too many cells: 52,428,800 is over the limit of 50,000,000 ({TIMES})"),
        ),
        (
            E::TooManyCells {
                cells: 25_000_000,
                limit: 20_000_000,
                desktop_limit: Some(50_000_000),
            },
            format!(
                "too many cells: 25,000,000 is over the limit of 20,000,000 ({TIMES}); the desktop app allows 50,000,000"
            ),
        ),
        (
            E::TooManyCells {
                cells: u64::MAX,
                limit: 1,
                desktop_limit: None,
            },
            format!(
                "too many cells: 18,446,744,073,709,551,615 is over the limit of 1 ({TIMES})"
            ),
        ),
        (
            E::TooManyCells {
                cells: 0,
                limit: 0,
                desktop_limit: None,
            },
            format!("too many cells: 0 is over the limit of 0 ({TIMES})"),
        ),
        (
            E::TooManyCells {
                cells: 999,
                limit: 1_000,
                desktop_limit: None,
            },
            format!("too many cells: 999 is over the limit of 1,000 ({TIMES})"),
        ),
        (E::CelSize, "a cel does not match the canvas size".into()),
        (E::UnknownGlyph { id: 7 }, "unknown glyph 7".into()),
        (E::UnknownColor { id: 3 }, "unknown color 3".into()),
        (E::BadTag { index: 2 }, "tag 2 does not fit the frames".into()),
        (E::BadMirror, "a mirror axis lies outside the canvas".into()),
        (
            E::BadPicture,
            "a picture is at least 1 by 1 pixel and holds 4 bytes per pixel".into(),
        ),
        (
            E::BadPlacement {
                max_width: 65_536,
                max_offset: 1_048_576,
            },
            "a reference needs an opacity of 0 to 100, a width of 1 to 65536 pixels and a position within 1048576 pixels of the corner".into(),
        ),
        (
            E::Outdated,
            "the drawing changed since the layer was computed".into(),
        ),
        (
            E::BadCellSize { max: 64 },
            "cell size must be 1 to 64 pixels per side".into(),
        ),
        (
            E::BadBitmapSize,
            "glyph bitmap does not match the cell size".into(),
        ),
        (E::DuplicateId { id: 5 }, "glyph 5 is defined twice".into()),
        (
            E::IdExhausted,
            "no unused glyph identifier remains".into(),
        ),
        (
            E::TooManyGlyphs { max: 65_536 },
            "a font holds at most 65536 glyphs".into(),
        ),
        (E::UnusableCharacter, "use a printable character".into()),
        (
            E::CharacterTaken { ch: 'A' },
            "another glyph already stands for A".into(),
        ),
        (E::NoSuchCel, "no such layer or frame".into()),
        (E::OutOfBounds, "cell outside the canvas".into()),
        (E::BadCanvas, "the canvas does not fit the document".into()),
        (E::NoReference, "the drawing has no reference".into()),
        (E::ColorInUse { id: 4 }, "color 4 is still in use".into()),
        (
            E::TooManyCellsNotice {
                cells: 25_000_000,
                limit: 20_000_000,
                desktop_limit: Some(50_000_000),
            },
            format!(
                "Too many cells: 25,000,000 is over the limit of 20,000,000 ({TIMES}); the desktop app allows 50,000,000"
            ),
        ),
        (E::LayerLocked, "Layer locked: unlock it to type".into()),
        (E::NoSuchFrame, "no such frame".into()),
        (E::BadScale { max: 64 }, "scale must be 1 to 64".into()),
        (
            E::ExportTooLargeAtScaleOne,
            "the image would be too large even at scale 1; use a smaller canvas or font".into(),
        ),
        (
            E::ExportTooLarge,
            "the image would be too large; lower the scale".into(),
        ),
        (
            E::EncodePng {
                message: "boom".into(),
            },
            "PNG encoding failed: boom".into(),
        ),
        (E::ExportFinished, "the export already finished".into()),
        (
            E::GifBadScale { max: 64 },
            "GIF: scale must be 1 to 64".into(),
        ),
        (
            E::GifTooLarge,
            "GIF: image too large; reduce the scale or canvas size".into(),
        ),
        (
            E::GifTooManyColorsTransparent,
            "GIF: too many colors for exact export: at most 255 opaque colors per image with transparency".into(),
        ),
        (
            E::GifTooManyColors,
            "GIF: too many colors for exact export: at most 256 colors per image".into(),
        ),
        (
            E::GifFileTooLarge,
            "GIF: file too large; reduce the scale or animation length".into(),
        ),
        (
            E::GifOutOfMemory,
            "GIF: not enough memory; reduce the scale or canvas size".into(),
        ),
        (E::GifPlaybackTooLarge, "GIF: file too large".into()),
        (E::GifPlaybackSize, "GIF: image too large or empty".into()),
        (E::GifNoImages, "GIF: animation has no images".into()),
        (
            E::GifUnsupportedDisposal,
            "GIF: unsupported disposal in prepared animation".into(),
        ),
        (E::GifOutsideCanvas, "GIF: frame outside canvas".into()),
        (E::GifFinished, "GIF: export already finished".into()),
        (
            E::GifCodec {
                message: "bad lzw".into(),
            },
            "GIF: bad lzw".into(),
        ),
        (E::GifInternal { what: "no palette" }, "GIF: no palette".into()),
        (E::Overflow, "file too large".into()),
        (
            E::ImportInvalidOptions {
                max_cell: 64,
                max_pixel_height: 256.0,
            },
            "Use cells from 1 to 64 pixels, a finite pixel height above 0 and at most 256, and a threshold from 1 to 255.".into(),
        ),
        (
            E::ImportFileTooLarge { mib: 16 },
            "Font file exceeds the 16 MiB import limit.".into(),
        ),
        (
            E::ImportInvalidFont,
            "This file is not a valid supported outline font.".into(),
        ),
        (
            E::ImportNoCharacters,
            "This font has no supported non-control Unicode characters.".into(),
        ),
        (
            E::ImportTooManyGlyphs { limit: 65_536 },
            "Font exceeds the 65536 character import limit.".into(),
        ),
        (
            E::ImportResourceLimit,
            "Font exceeds an import resource limit (64 Mi pixels, 1024 pixels per raster side, 8192 outline commands per glyph, 4 Mi commands in total, 32 Ki glyph parts walked per glyph, 16 Mi in total, 64 Ki charstring operations per glyph, 32 Mi in total, or 64 character maps). Try smaller cells or a smaller pixel height.".into(),
        ),
        (E::ImportFinished, "This import already finished.".into()),
        (
            E::NotAnImage,
            "This file is not a PNG, JPEG or GIF image.".into(),
        ),
        (
            E::Unreadable {
                detail: "eof".into(),
            },
            "The image could not be read: eof".into(),
        ),
        (
            E::TooManyPixels { millions: 67 },
            "The image is too large: it has more than 67 million pixels. Reduce it first.".into(),
        ),
        (
            E::ReferenceTooLarge { mib: 32 },
            "the reference image is larger than 32 MiB".into(),
        ),
        (
            E::TooManyFrames { max: 1000 },
            "This GIF has too many images to convert (at most 1000).".into(),
        ),
        (
            E::AnimationTooLarge,
            "This GIF is too large to convert.".into(),
        ),
        (
            E::FormatLine {
                line: 3,
                message: "bad row".into(),
            },
            "line 3: bad row".into(),
        ),
        (E::ConvertNoFrame, "The image holds no picture.".into()),
        (E::ConvertFrameSize, "The image could not be read.".into()),
        (E::ConvertEmptyGrid, "The drawing has no cells.".into()),
        (
            E::ConvertTooLarge,
            "This drawing is too large to convert.".into(),
        ),
        (
            E::RenderOutsideCanvas,
            "the rectangle reaches outside the canvas".into(),
        ),
        (E::RenderEmpty, "the image would have no pixels".into()),
        (E::RenderTooLarge, "the image would be too large".into()),
        (
            E::RenderOutOfMemory,
            "not enough memory for the image".into(),
        ),
    ]
}

#[test]
fn error_phrases_are_the_former_ones() {
    for (key, text) in cases() {
        assert_eq!(key.show(), text);
        assert_eq!(key.to_string(), text);
    }
}
