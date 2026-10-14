use std::fmt;

use asciitect_core::Document;
use asciitect_render::{Image, MAX_PIXELS, MAX_SCALE, RenderError, render_frame};

/// Why a PNG or text export failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExportError {
    /// The frame index does not exist.
    NoSuchFrame,
    /// The scale is outside 1 to `asciitect_render::MAX_SCALE`.
    BadScale,
    /// The image would exceed `asciitect_render::MAX_PIXELS`; `even_at_scale_one` when no
    /// scale would do, and only a smaller canvas or font can help.
    TooLarge { even_at_scale_one: bool },
    /// The PNG encoder failed, with its message.
    Encode(String),
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchFrame => write!(f, "no such frame"),
            Self::BadScale => write!(f, "scale must be 1 to {MAX_SCALE}"),
            Self::TooLarge {
                even_at_scale_one: true,
            } => write!(
                f,
                "the image would be too large even at scale 1; use a smaller canvas or font"
            ),
            Self::TooLarge {
                even_at_scale_one: false,
            } => write!(f, "the image would be too large; lower the scale"),
            Self::Encode(message) => write!(f, "PNG encoding failed: {message}"),
        }
    }
}

impl std::error::Error for ExportError {}

/// Encodes RGBA pixels as a PNG file.
pub fn encode_png(image: &Image) -> Result<Vec<u8>, ExportError> {
    let encode = |e: png::EncodingError| ExportError::Encode(e.to_string());
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, image.width, image.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(encode)?;
    writer.write_image_data(&image.rgba).map_err(encode)?;
    writer.finish().map_err(encode)?;
    Ok(bytes)
}

/// Renders one frame, layers merged, as a PNG file. Transparent backgrounds stay transparent.
pub fn export_png(doc: &Document, frame: usize, scale: u32) -> Result<Vec<u8>, ExportError> {
    if frame >= doc.frames().len() {
        return Err(ExportError::NoSuchFrame);
    }
    if !(1..=MAX_SCALE).contains(&scale) {
        return Err(ExportError::BadScale);
    }
    let image = render_frame(doc, frame, scale).map_err(|error| match error {
        RenderError::NoSuchFrame => ExportError::NoSuchFrame,
        RenderError::BadScale => ExportError::BadScale,
        RenderError::OutsideCanvas | RenderError::Empty | RenderError::TooLarge => {
            let pixels = u64::from(doc.cols())
                * u64::from(doc.font.cell_w())
                * u64::from(doc.rows())
                * u64::from(doc.font.cell_h());
            ExportError::TooLarge {
                even_at_scale_one: pixels > MAX_PIXELS,
            }
        }
    })?;
    encode_png(&image)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::default_font;

    fn decode(bytes: &[u8]) -> Image {
        let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
            .read_info()
            .unwrap();
        let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut rgba).unwrap();
        rgba.truncate(info.buffer_size());
        Image {
            width: info.width,
            height: info.height,
            rgba,
        }
    }

    #[test]
    fn a_png_decodes_back_to_the_same_pixels() {
        let image = Image {
            width: 2,
            height: 1,
            rgba: vec![255, 0, 0, 255, 0, 0, 0, 0],
        };
        let bytes = encode_png(&image).unwrap();
        assert_eq!(&bytes[..4], &[0x89, b'P', b'N', b'G']);
        assert_eq!(decode(&bytes), image);
    }

    #[test]
    fn export_reports_what_cannot_be_rendered() {
        let doc = Document::new(2, 2, default_font()).unwrap();
        assert_eq!(decode(&export_png(&doc, 0, 3).unwrap()).width, 48);
        assert_eq!(
            export_png(&doc, 1, 1).unwrap_err(),
            ExportError::NoSuchFrame
        );
        assert_eq!(export_png(&doc, 0, 0).unwrap_err(), ExportError::BadScale);
        assert_eq!(export_png(&doc, 0, 65).unwrap_err(), ExportError::BadScale);
        let huge = Document::new(1024, 1024, default_font()).unwrap();
        assert_eq!(
            export_png(&huge, 0, 2).unwrap_err(),
            ExportError::TooLarge {
                even_at_scale_one: false
            }
        );
        let huger = Document::new(1024, 1024, asciitect_core::Font::new(64, 64).unwrap()).unwrap();
        assert_eq!(
            export_png(&huger, 0, 1).unwrap_err(),
            ExportError::TooLarge {
                even_at_scale_one: true
            }
        );
        assert_eq!(
            export_png(&huger, 0, 2).unwrap_err(),
            ExportError::TooLarge {
                even_at_scale_one: true
            },
            "a larger scale gets the same advice"
        );
    }

    #[test]
    fn each_export_error_tells_the_user_what_to_change() {
        assert_eq!(ExportError::NoSuchFrame.to_string(), "no such frame");
        assert_eq!(ExportError::BadScale.to_string(), "scale must be 1 to 64");
        assert_eq!(
            ExportError::TooLarge {
                even_at_scale_one: false
            }
            .to_string(),
            "the image would be too large; lower the scale"
        );
        assert_eq!(
            ExportError::TooLarge {
                even_at_scale_one: true
            }
            .to_string(),
            "the image would be too large even at scale 1; use a smaller canvas or font"
        );
    }

    #[test]
    fn pixels_that_do_not_fill_the_image_fail_with_the_message_of_the_encoder() {
        let image = Image {
            width: 2,
            height: 1,
            rgba: vec![0; 4],
        };
        let error = encode_png(&image).unwrap_err();
        assert_eq!(
            error.to_string(),
            "PNG encoding failed: wrong data size, expected 8 got 4"
        );
    }
}
