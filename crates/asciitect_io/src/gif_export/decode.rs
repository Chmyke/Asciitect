//! Incremental playback of prepared GIF bytes; at most one composited image is retained.

use std::io::Cursor;
use std::num::NonZeroU64;
use std::sync::Arc;

use asciitect_render::Image;
use asciitect_text::GifDefect;

use super::{GifError, MAX_GIF_BYTES, MAX_GIF_PIXELS};

/// Plays a GIF made by `export_gif` back one composited image at a time.
pub struct GifPlayback {
    bytes: Arc<[u8]>,
    decoder: gif::Decoder<Cursor<Arc<[u8]>>>,
    image: Image,
    clear: Option<(u32, u32, u32, u32)>,
    delay: u32,
    looping: bool,
    started: bool,
    ended: bool,
}

impl GifPlayback {
    /// Only prepared Asciitect GIFs are accepted; no import or arbitrary disposal modes.
    pub fn new(bytes: Arc<[u8]>) -> Result<Self, GifError> {
        if bytes.len() > MAX_GIF_BYTES {
            return Err(GifError::PlaybackTooLarge);
        }
        let decoder = decoder(bytes.clone())?;
        let (width, height) = (u32::from(decoder.width()), u32::from(decoder.height()));
        if width == 0 || height == 0 || u64::from(width) * u64::from(height) > MAX_GIF_PIXELS {
            return Err(GifError::PlaybackSize);
        }
        let looping = decoder.repeat() == gif::Repeat::Infinite;
        Ok(Self {
            bytes,
            decoder,
            image: Image {
                width,
                height,
                rgba: vec![0; (width * height * 4) as usize],
            },
            clear: None,
            delay: 0,
            looping,
            started: false,
            ended: false,
        })
    }

    /// The image shown now; fully transparent before the first `advance`.
    pub fn image(&self) -> &Image {
        &self.image
    }
    /// How long the current image shows, in milliseconds: a multiple of 10, at least 10; 0 on a
    /// new playback until the first `advance`, and left unchanged by `restart`.
    pub fn delay_ms(&self) -> u32 {
        self.delay
    }
    /// Whether the GIF asks to repeat forever.
    pub fn looping(&self) -> bool {
        self.looping
    }

    /// Goes back to before the first image, clearing the picture.
    pub fn restart(&mut self) -> Result<(), GifError> {
        self.decoder = decoder(self.bytes.clone())?;
        self.image.rgba.fill(0);
        self.clear = None;
        self.started = false;
        self.ended = false;
        Ok(())
    }

    /// Composites the next image; returns false once a non-looping animation has ended, while a
    /// looping one starts over.
    pub fn advance(&mut self) -> Result<bool, GifError> {
        if self.ended {
            return Ok(false);
        }
        let Some(frame) = self.decoder.read_next_frame().map_err(decoding)? else {
            if !self.started {
                return Err(GifError::NoImages);
            }
            if self.looping {
                self.restart()?;
                return self.advance();
            }
            self.ended = true;
            return Ok(false);
        };
        if frame.dispose == gif::DisposalMethod::Previous {
            return Err(GifError::UnsupportedDisposal);
        }
        let (left, top, width, height) = (
            u32::from(frame.left),
            u32::from(frame.top),
            u32::from(frame.width),
            u32::from(frame.height),
        );
        if left + width > self.image.width || top + height > self.image.height {
            return Err(GifError::OutsideCanvas);
        }
        if let Some((x, y, w, h)) = self.clear.take() {
            for row in y..y + h {
                let start = ((row * self.image.width + x) * 4) as usize;
                self.image.rgba[start..start + (w * 4) as usize].fill(0);
            }
        }
        for (index, pixel) in frame.buffer.as_chunks::<4>().0.iter().enumerate() {
            if pixel[3] != 0 {
                let x = index as u32 % width + left;
                let y = index as u32 / width + top;
                let offset = ((y * self.image.width + x) * 4) as usize;
                self.image.rgba[offset..offset + 4].copy_from_slice(pixel);
            }
        }
        if frame.dispose == gif::DisposalMethod::Background {
            self.clear = Some((left, top, width, height));
        }
        self.delay = u32::from(frame.delay).max(1) * 10;
        self.started = true;
        Ok(true)
    }
}

fn decoder(bytes: Arc<[u8]>) -> Result<gif::Decoder<Cursor<Arc<[u8]>>>, GifError> {
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);
    options.set_memory_limit(gif::MemoryLimit::Bytes(
        NonZeroU64::new(MAX_GIF_PIXELS * 4)
            .ok_or(GifError::Internal(GifDefect::InvalidMemoryLimit))?,
    ));
    options.check_frame_consistency(true);
    options.read_info(Cursor::new(bytes)).map_err(decoding)
}

fn decoding(error: gif::DecodingError) -> GifError {
    GifError::Codec(error.to_string())
}
