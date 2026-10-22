use asciitect_render::Image;
use asciitect_text::GifDefect;

use self::table::{Table, key};
use super::GifError;

/// The lookup table of colors, apart so that its slots can only be written by its own methods.
mod table {
    /// The most colors a GIF table holds.
    const CAPACITY: usize = 256;
    /// Slots of the lookup table: twice the colors it holds, so half of them stay empty and a
    /// search for a color always ends on an empty slot at the latest.
    const SLOT_BITS: u32 = 9;
    pub(super) const SLOTS: usize = 1 << SLOT_BITS;
    /// Set in the key of every color and in no empty slot, whose key is 0: black is a color too.
    const PRESENT: u32 = 1 << 24;

    /// The key of an opaque color: its three bytes and the presence bit.
    pub(super) fn key([r, g, b]: [u8; 3]) -> u32 {
        PRESENT | u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b)
    }

    /// The slot a search for `key` starts in: the top bits of a multiplicative hash.
    pub(super) fn slot(key: u32) -> usize {
        (key.wrapping_mul(0x9E37_79B1) >> (u32::BITS - SLOT_BITS)) as usize
    }

    /// Colors and the index each was given, by key: open addressing with linear probing. It
    /// stands in for a `BTreeMap` that was searched for every pixel of every image written.
    ///
    /// The slots are written by `insert` alone, which holds at most `CAPACITY` colors: that is
    /// what keeps `find` from ever looping over a table without an empty slot.
    pub(super) struct Table {
        keys: [u32; SLOTS],
        indices: [u8; SLOTS],
        len: usize,
    }

    impl Default for Table {
        fn default() -> Self {
            Self {
                keys: [0; SLOTS],
                indices: [0; SLOTS],
                len: 0,
            }
        }
    }

    impl Table {
        /// Where `key` lies: `Ok` with its slot, or `Err` with the empty slot it would take. The
        /// search ends because at most `CAPACITY` of the `SLOTS` are ever taken.
        pub(super) fn find(&self, key: u32) -> Result<usize, usize> {
            let mut at = slot(key);
            loop {
                match self.keys[at] {
                    0 => return Err(at),
                    found if found == key => return Ok(at),
                    _ => at = (at + 1) % SLOTS,
                }
            }
        }

        /// The index `key` was given, if it is held.
        pub(super) fn get(&self, key: u32) -> Option<u8> {
            self.find(key).ok().map(|at| self.indices[at])
        }

        /// How many colors are held.
        pub(super) fn len(&self) -> usize {
            self.len
        }

        /// Whether no color more can be held.
        pub(super) fn is_full(&self) -> bool {
            self.len == CAPACITY
        }

        /// Gives `key` the next index in the empty slot `at`, which `find` returned for it, and
        /// returns that index; `None`, changing nothing, when the table is full.
        pub(super) fn insert(&mut self, at: usize, key: u32) -> Option<u8> {
            if self.is_full() {
                return None;
            }
            debug_assert_eq!(self.keys[at], 0, "a color is only put in an empty slot");
            let index = self.len as u8;
            self.keys[at] = key;
            self.indices[at] = index;
            self.len += 1;
            Some(index)
        }
    }
}

#[derive(Default)]
pub(super) struct Colors {
    pub bytes: Vec<u8>,
    indices: Table,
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
            let key = key(rgb);
            if let Err(empty) = self.indices.find(key) {
                if self.indices.insert(empty, key).is_none() {
                    return false;
                }
                self.bytes.extend_from_slice(&rgb);
            }
        }
        true
    }

    pub fn finish(&mut self, transparent: bool) -> bool {
        if transparent {
            if self.indices.is_full() {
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
            return Err(GifError::TooManyColors { transparent });
        }
        Ok(colors)
    }

    pub fn index(&self, pixel: &[u8]) -> Result<u8, GifError> {
        if pixel[3] == 0 {
            self.transparent
                .ok_or(GifError::Internal(GifDefect::MissingTransparencyEntry))
        } else {
            self.indices
                .get(key([pixel[0], pixel[1], pixel[2]]))
                .ok_or(GifError::Internal(GifDefect::MissingExactColor))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::table::{SLOTS, slot};
    use super::*;

    fn image(pixels: &[[u8; 4]]) -> Image {
        Image {
            width: pixels.len() as u32,
            height: 1,
            rgba: pixels.concat(),
        }
    }

    /// `count` distinct opaque colors, the first one `[0, 0, 0]`.
    fn distinct(count: usize) -> Vec<[u8; 4]> {
        (0..count)
            .map(|n| [(n >> 8) as u8, n as u8, (n % 7) as u8, 255])
            .collect()
    }

    #[test]
    fn each_color_is_found_at_the_index_it_was_added_at() {
        let pixels = [
            [9, 9, 9, 255],
            [1, 2, 3, 255],
            [255, 255, 255, 255],
            [0, 0, 0, 255],
            [1, 2, 3, 255],
            [9, 9, 9, 255],
        ];
        let mut colors = Colors::default();
        assert!(colors.include(&image(&pixels)));
        assert_eq!(colors.bytes, [9, 9, 9, 1, 2, 3, 255, 255, 255, 0, 0, 0]);
        for (pixel, index) in pixels.iter().zip([0, 1, 2, 3, 1, 0]) {
            assert_eq!(colors.index(pixel).unwrap(), index);
        }
        // Black is a color like another: it is not the mark of an empty slot.
        let mut empty = Colors::default();
        assert!(empty.include(&image(&[[5, 5, 5, 255]])));
        assert_eq!(
            empty.index(&[0, 0, 0, 255]),
            Err(GifError::Internal(GifDefect::MissingExactColor))
        );
    }

    #[test]
    fn a_color_is_known_by_its_rgb_alone_and_a_clear_pixel_adds_none() {
        let mut colors = Colors::default();
        assert!(colors.include(&image(&[[7, 8, 9, 255], [200, 100, 50, 0], [7, 8, 9, 128]])));
        assert_eq!(colors.bytes, [7, 8, 9]);
        assert_eq!(colors.index(&[7, 8, 9, 1]).unwrap(), 0);
        assert_eq!(
            colors.index(&[200, 100, 50, 255]),
            Err(GifError::Internal(GifDefect::MissingExactColor))
        );
    }

    #[test]
    fn a_table_takes_256_colors_and_refuses_the_257th_leaving_the_others_found() {
        let all = distinct(257);
        let mut colors = Colors::default();
        assert!(colors.include(&image(&all[..256])));
        assert_eq!(colors.bytes.len(), 256 * 3);
        // A color already held is no new one, even in a full table.
        assert!(colors.include(&image(&all[100..200])));
        assert!(!colors.include(&image(&all[255..])));
        assert_eq!(colors.bytes.len(), 256 * 3);
        for (index, pixel) in all[..256].iter().enumerate() {
            assert_eq!(colors.index(pixel).unwrap(), index as u8);
        }
        assert_eq!(
            colors.index(&all[256]),
            Err(GifError::Internal(GifDefect::MissingExactColor))
        );
    }

    #[test]
    fn transparency_takes_the_entry_after_the_last_color_or_is_refused_in_a_full_table() {
        let some = distinct(3);
        let mut colors = Colors::default();
        assert!(colors.include(&image(&some)));
        assert_eq!(
            colors.index(&[0, 0, 0, 0]),
            Err(GifError::Internal(GifDefect::MissingTransparencyEntry))
        );
        assert!(colors.finish(true));
        assert_eq!(colors.transparent, Some(3));
        assert_eq!(colors.bytes.len(), 4 * 3);
        assert_eq!(colors.index(&[40, 50, 60, 0]).unwrap(), 3);

        let mut room = Colors::default();
        assert!(room.include(&image(&distinct(255))));
        assert!(room.finish(true));
        assert_eq!(room.transparent, Some(255));

        let mut full = Colors::default();
        assert!(full.include(&image(&distinct(256))));
        assert!(!full.finish(true));
        assert!(full.finish(false));
        assert_eq!(full.transparent, None);
    }

    #[test]
    fn an_image_without_a_color_still_has_a_one_entry_table() {
        let mut colors = Colors::default();
        assert!(colors.finish(false));
        assert_eq!(colors.bytes, [0, 0, 0]);
        let clear = Colors::for_image(&image(&[[1, 1, 1, 0]]), true).unwrap();
        assert_eq!(clear.transparent, Some(0));
        assert_eq!(clear.bytes, [0, 0, 0]);
    }

    #[test]
    fn for_image_refuses_what_a_table_cannot_hold_and_names_the_limit() {
        assert_eq!(
            Colors::for_image(&image(&distinct(257)), false).err(),
            Some(GifError::TooManyColors { transparent: false })
        );
        assert_eq!(
            Colors::for_image(&image(&distinct(256)), true).err(),
            Some(GifError::TooManyColors { transparent: true })
        );
        assert!(Colors::for_image(&image(&distinct(256)), false).is_ok());
    }

    /// `count` distinct opaque colors whose search starts in the slot `target`.
    fn colliding(target: usize, count: usize) -> Vec<[u8; 4]> {
        (0..=0xff_ffffu32)
            .map(|rgb| [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8])
            .filter(|&rgb| slot(key(rgb)) == target)
            .take(count)
            .map(|[r, g, b]| [r, g, b, 255])
            .collect()
    }

    #[test]
    fn colors_that_start_in_the_same_slot_are_all_found_around_the_end_of_the_table_too() {
        for target in [0, 255, SLOTS - 1] {
            let pixels = colliding(target, 257);
            assert_eq!(pixels.len(), 257);
            let mut colors = Colors::default();
            assert!(colors.include(&image(&pixels[..256])));
            for (index, pixel) in pixels[..256].iter().enumerate() {
                assert_eq!(colors.index(pixel).unwrap(), index as u8, "slot {target}");
            }
            // The search for a color that is not there ends, though every slot it meets is taken.
            assert_eq!(
                colors.index(&pixels[256]),
                Err(GifError::Internal(GifDefect::MissingExactColor))
            );
            assert!(!colors.include(&image(&pixels[256..])));
        }
    }
}
