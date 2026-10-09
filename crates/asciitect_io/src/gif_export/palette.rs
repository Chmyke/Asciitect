use std::collections::BTreeMap;

use asciitect_render::Image;

use super::{GifError, codec};

#[derive(Default)]
pub(super) struct Colors {
    pub bytes: Vec<u8>,
    indices: BTreeMap<[u8; 3], u8>,
    pub transparent: Option<u8>,
}

impl Colors {
    pub fn include(&mut self, image: &Image) -> bool {
        for pixel in image
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|pixel| pixel[3] != 0)
        {
            let rgb = [pixel[0], pixel[1], pixel[2]];
            if !self.indices.contains_key(&rgb) {
                if self.indices.len() == 256 {
                    return false;
                }
                let index = self.indices.len() as u8;
                self.indices.insert(rgb, index);
                self.bytes.extend_from_slice(&rgb);
            }
        }
        true
    }

    pub fn finish(&mut self, transparent: bool) -> bool {
        if transparent {
            if self.indices.len() == 256 {
                return false;
            }
            self.transparent = Some(self.indices.len() as u8);
            self.bytes.extend_from_slice(&[0, 0, 0]);
        }
        if self.bytes.is_empty() {
            self.bytes.extend_from_slice(&[0, 0, 0]);
        }
        true
    }

    pub fn for_image(image: &Image, transparent: bool) -> Result<Self, GifError> {
        let mut colors = Self::default();
        if !colors.include(image) || !colors.finish(transparent) {
            return Err(codec(if transparent {
                "too many colors for exact export: at most 255 opaque colors per image with transparency"
            } else {
                "too many colors for exact export: at most 256 colors per image"
            }));
        }
        Ok(colors)
    }

    pub fn index(&self, pixel: &[u8]) -> Result<u8, GifError> {
        if pixel[3] == 0 {
            self.transparent
                .ok_or_else(|| codec("missing transparency entry"))
        } else {
            self.indices
                .get(&[pixel[0], pixel[1], pixel[2]])
                .copied()
                .ok_or_else(|| codec("missing exact color"))
        }
    }
}
