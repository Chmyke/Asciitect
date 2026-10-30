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
            E::BadBlocks,
            "the drawings of the frames are not in one run per layer".into(),
        ),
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
            E::BadGroups { max_depth: 8 },
            "a layer is deeper than its group allows, or in more than 8 groups".into(),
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
        (
            E::FilterLayerLocked,
            "Layer locked or a group: pick an unlocked layer to apply a filter".into(),
        ),
        (
            E::PosedLayer,
            "Layer turned or scaled: this tool needs it straight".into(),
        ),
        (
            E::EffectLimit { max: 8 },
            "A layer holds 8 effects at most".into(),
        ),
        (
            E::ApplyLayerLocked,
            "A layer is locked: unlock it to apply the effect".into(),
        ),
        (
            E::ApplyEffectOff,
            "Effect turned off: turn it on to apply it".into(),
        ),
        (
            E::ApplyEffectNotFirst,
            "Only the first effect applies: move it to the top".into(),
        ),
        (
            E::ApplyGroupHasEffects,
            "A layer in the group has an effect on: apply or turn it off first".into(),
        ),
        (
            E::ApplyFontTrial,
            "Fonts are being tried: apply or cancel the font first".into(),
        ),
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
        (
            E::GifInternal {
                what: GifDefect::LostState,
            },
            "GIF: export lost its state".into(),
        ),
        (
            E::GifInternal {
                what: GifDefect::MissingFrame,
            },
            "GIF: missing frame".into(),
        ),
        (
            E::GifInternal {
                what: GifDefect::RenderFailed,
            },
            "GIF: could not render frame".into(),
        ),
        (
            E::GifInternal {
                what: GifDefect::InvalidMemoryLimit,
            },
            "GIF: invalid memory limit".into(),
        ),
        (
            E::GifInternal {
                what: GifDefect::MissingPalette,
            },
            "GIF: missing palette".into(),
        ),
        (
            E::GifInternal {
                what: GifDefect::MissingTransparencyEntry,
            },
            "GIF: missing transparency entry".into(),
        ),
        (
            E::GifInternal {
                what: GifDefect::MissingExactColor,
            },
            "GIF: missing exact color".into(),
        ),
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
                reason: Box::new(E::ReadCutShort),
            },
            "The image could not be read: unexpected end of file".into(),
        ),
        (E::ReadAlready, "it was read already".into()),
        (E::ReadTooBig { mib: 64 }, "it is larger than 64 MiB".into()),
        (
            E::ReadPixelBytes {
                bytes: 17,
                width: 2,
                height: 2,
            },
            "17 bytes of pixels are not an image of 2 by 2 pixels".into(),
        ),
        (
            E::ReadNoMemory,
            "there is not enough memory to read it".into(),
        ),
        (
            E::ReadColorKind,
            "its colors are of a kind that is not read".into(),
        ),
        (E::ReadHeader, "its header could not be read".into()),
        (E::ReadCutShort, "unexpected end of file".into()),
        (E::ReadJpegDamaged, "the JPEG data is damaged".into()),
        (E::ReadNoScreen, "its screen has no size".into()),
        (E::ReadNoImage, "it holds no image".into()),
        (
            E::ReadCodec {
                message: "decoder words".into(),
            },
            "decoder words".into(),
        ),
        (
            E::PictureBytes {
                bytes: 15,
                width: 2,
                height: 2,
            },
            "15 bytes of pixels cannot make a picture of 2 by 2 pixels".into(),
        ),
        (
            E::PictureTooBig {
                width: 9000,
                height: 3,
                max_side: 8192,
                max_pixels: 67_108_864,
            },
            "9000 by 3 pixels is more than 8192 on a side or 67108864 in all".into(),
        ),
        (
            E::ReferenceNotRgba,
            "the reference image must be an 8-bit RGBA PNG".into(),
        ),
        (
            E::ReferenceSide {
                max_side: 8192,
                max_pixels: 67_108_864,
            },
            "the reference image is larger than 8192 pixels on a side or 67108864 pixels in all"
                .into(),
        ),
        (
            E::ReferenceDamaged {
                detail: "bad crc".into(),
            },
            "the reference image is damaged: bad crc".into(),
        ),
        (
            E::ReferenceEndsEarly,
            "the reference image is damaged: it ends before its last row".into(),
        ),
        (
            E::ReferenceRowWidth,
            "the reference image is damaged: a row is not as wide as the image".into(),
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
                message: Box::new(E::FileTrailing),
            },
            "line 3: unexpected content at the end of the file".into(),
        ),
        (E::FileUnexpectedEnd, "unexpected end of file".into()),
        (
            E::FileExpected {
                keyword: "canvas".into(),
            },
            "expected `canvas`".into(),
        ),
        (
            E::FileValueCount {
                keyword: "frame".into(),
                count: 1,
            },
            "`frame` takes 1 value(s)".into(),
        ),
        (
            E::FileBadNumber { text: "x".into() },
            "`x` is not a valid number".into(),
        ),
        (
            E::FileTrailing,
            "unexpected content at the end of the file".into(),
        ),
        (
            E::FileNotOfKind {
                kind: FormatKind::Project,
            },
            "not an Asciitect project file".into(),
        ),
        (
            E::FileNotOfKind {
                kind: FormatKind::Font,
            },
            "not an Asciitect font file".into(),
        ),
        (
            E::FileNeedsNewer {
                kind: FormatKind::Font,
                version: 9,
            },
            "this font file needs a newer version of Asciitect (format 9)".into(),
        ),
        (
            E::FileAlreadyRead {
                kind: FormatKind::Project,
            },
            "the project was already read".into(),
        ),
        (
            E::FileAlreadyRead {
                kind: FormatKind::Font,
            },
            "the font was already read".into(),
        ),
        (
            E::FileBadCharacter { text: "q".into() },
            "`q` is not a valid character".into(),
        ),
        (
            E::FileGlyphRow { width: 8 },
            "a glyph row must be 8 characters of `.` or `#`".into(),
        ),
        (
            E::FileBadColor { text: "zz".into() },
            "`zz` is not a color".into(),
        ),
        (
            E::FileCellShape {
                text: "round".into(),
            },
            "unknown cell shape \"round\": expected native or square".into(),
        ),
        (
            E::FileMirrorSyntax {
                axis: MirrorAxis::Vertical,
                text: "x".into(),
            },
            "mirror vertical axis \"x\" is not a place in half cells or -".into(),
        ),
        (
            E::FileMirrorOutside {
                axis: MirrorAxis::Horizontal,
                place: 40,
                max: 15,
            },
            "mirror horizontal axis 40 is outside the canvas: expected 1 to 15".into(),
        ),
        (
            E::FileExpectedLayer,
            "expected `layer <visible|hidden> <unlocked|locked> <name>`".into(),
        ),
        (E::FileExpectedTag, "expected `tag <from> <to> <name>`".into()),
        (
            E::FileGroupState { text: "ajar".into() },
            "unknown group state \"ajar\": expected open or closed".into(),
        ),
        (
            E::FileMotionProperty { text: "tilt".into() },
            "unknown property \"tilt\": expected position, anchor, scale, rotation or opacity"
                .into(),
        ),
        (
            E::FileMotionCurve { text: "wavy".into() },
            "unknown curve \"wavy\": expected linear, ease-in, ease-out, ease-in-out or hold"
                .into(),
        ),
        (
            E::FileMotionValue { text: "0".into() },
            "\"0\" is not a value this property can take".into(),
        ),
        (
            E::FileMotionOrder,
            "motion lines go by property (position, anchor, scale, rotation, opacity), a value first, keys on increasing images"
                .into(),
        ),
        (
            E::FileMotionFrame { frame: 9, frames: 4 },
            "a key on image 9, but the file has 4 images".into(),
        ),
        (
            E::FileEffectLine {
                text: "effect hue maybe".into(),
            },
            "\"effect hue maybe\" is not `effect <id> <on|off>`".into(),
        ),
        (
            E::FileEffectParam {
                text: "param 9 value 3".into(),
            },
            "\"param 9 value 3\" is not a setting this effect can take".into(),
        ),
        (
            E::FileEffectOrder,
            "effect settings go in order, a value first, keys on increasing images".into(),
        ),
        (
            E::FileExpectedCel { layer: 1, frame: 2 },
            "expected `cel 1 2`".into(),
        ),
        (
            E::FileCellCount {
                expected: 4,
                found: 3,
            },
            "expected 4 cells, found 3".into(),
        ),
        (
            E::FileBadCell { token: "a:b".into() },
            "bad cell `a:b`".into(),
        ),
        (
            E::FileVisibility {
                text: "maybe".into(),
            },
            "unknown visibility \"maybe\": expected visible or hidden".into(),
        ),
        (
            E::FileOpacity,
            "the opacity of the reference is 0 to 100".into(),
        ),
        (
            E::FileReferenceWidth { max: 65_536 },
            "the width of the reference is 1 to 65536 pixels".into(),
        ),
        (
            E::FileReferencePosition { max: 1_048_576 },
            "the position of the reference is within 1048576 pixels of the corner".into(),
        ),
        (
            E::FileImageTooLong,
            "the image is longer than the `png` line says".into(),
        ),
        (
            E::FileExpectedBase64,
            "expected a line of base64 text".into(),
        ),
        (
            E::FileImagePadding,
            "`=` ends the image: only its last line is padded".into(),
        ),
        (E::FigNotFont, "This is not a FIGlet font.".into()),
        (
            E::FigCompressed,
            "This FIGlet font is compressed: unzip it first.".into(),
        ),
        (E::FigNotUtf8, "This TOIlet font is not valid UTF-8.".into()),
        (E::FigBadHeader, "not a valid FIGlet header".into()),
        (E::FigNoEndMark, "a character row has no end mark".into()),
        (
            E::FigBadCode {
                text: "0xZZ".into(),
            },
            "`0xZZ` is not a valid character code".into(),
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
