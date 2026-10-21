/// An opaque 24-bit color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    /// Makes a color from its red, green and blue components.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Parses exactly six hexadecimal digits, e.g. `58a6ff`.
    pub fn from_hex(text: &str) -> Option<Self> {
        if text.len() != 6 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let value = u32::from_str_radix(text, 16).ok()?;
        Some(Self::new(
            (value >> 16) as u8,
            (value >> 8) as u8,
            value as u8,
        ))
    }

    /// Six lowercase hexadecimal digits without `#`, as `from_hex` reads them.
    pub fn to_hex(self) -> String {
        format!("{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

/// Index of a color in the document palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ColorId(pub u32);

/// The document colors. Entries are appended and edited; only undoing the edit that appended
/// them removes some, from the end, once no cell refers to them (`Op::TruncatePalette`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Palette {
    colors: Vec<Rgb>,
}

#[cfg(any(test, feature = "testing"))]
const VGA_16: [(u8, u8, u8); 16] = [
    (0x00, 0x00, 0x00),
    (0x00, 0x00, 0xaa),
    (0x00, 0xaa, 0x00),
    (0x00, 0xaa, 0xaa),
    (0xaa, 0x00, 0x00),
    (0xaa, 0x00, 0xaa),
    (0xaa, 0x55, 0x00),
    (0xaa, 0xaa, 0xaa),
    (0x55, 0x55, 0x55),
    (0x55, 0x55, 0xff),
    (0x55, 0xff, 0x55),
    (0x55, 0xff, 0xff),
    (0xff, 0x55, 0x55),
    (0xff, 0x55, 0xff),
    (0xff, 0xff, 0x55),
    (0xff, 0xff, 0xff),
];

/// Resurrect 64 by Kerrie Lake (lospec.com/palette-list/resurrect-64), in its published order.
const RESURRECT_64: [u32; 64] = [
    0x2e222f, 0x3e3546, 0x625565, 0x966c6c, 0xab947a, 0x694f62, 0x7f708a, 0x9babb2, 0xc7dcd0,
    0xffffff, 0x6e2727, 0xb33831, 0xea4f36, 0xf57d4a, 0xae2334, 0xe83b3b, 0xfb6b1d, 0xf79617,
    0xf9c22b, 0x7a3045, 0x9e4539, 0xcd683d, 0xe6904e, 0xfbb954, 0x4c3e24, 0x676633, 0xa2a947,
    0xd5e04b, 0xfbff86, 0x165a4c, 0x239063, 0x1ebc73, 0x91db69, 0xcddf6c, 0x313638, 0x374e4a,
    0x547e64, 0x92a984, 0xb2ba90, 0x0b5e65, 0x0b8a8f, 0x0eaf9b, 0x30e1b9, 0x8ff8e2, 0x323353,
    0x484a77, 0x4d65b4, 0x4d9be6, 0x8fd3ff, 0x45293f, 0x6b3e75, 0x905ea9, 0xa884f3, 0xeaaded,
    0x753c54, 0xa24b6f, 0xcf657f, 0xed8099, 0x831c5d, 0xc32454, 0xf04f78, 0xf68181, 0xfca790,
    0xfdcbb0,
];

/// Shown in the credits: where the palette of a new document comes from.
pub const DEFAULT_PALETTE_CREDIT: &str = "The default palette is Resurrect 64 by Kerrie Lake.";

impl Palette {
    /// An empty palette.
    pub fn new() -> Self {
        Self::default()
    }

    /// A palette holding these colors in order, so `ColorId(i)` names `colors[i]`.
    pub fn from_colors(colors: Vec<Rgb>) -> Self {
        Self { colors }
    }

    /// The classic 16 text-mode colors, black first and white last.
    #[cfg(any(test, feature = "testing"))]
    pub fn vga_16() -> Self {
        Self::from_colors(VGA_16.iter().map(|&(r, g, b)| Rgb::new(r, g, b)).collect())
    }

    /// The palette of a new document.
    pub fn resurrect_64() -> Self {
        Self::from_colors(
            RESURRECT_64
                .iter()
                .map(|&v| Rgb::new((v >> 16) as u8, (v >> 8) as u8, v as u8))
                .collect(),
        )
    }

    /// Number of colors.
    pub fn len(&self) -> usize {
        self.colors.len()
    }

    /// Whether the palette has no color.
    pub fn is_empty(&self) -> bool {
        self.colors.is_empty()
    }

    /// All colors, in `ColorId` order.
    pub fn colors(&self) -> &[Rgb] {
        &self.colors
    }

    /// The color of `id`, or `None` if `id` is unknown.
    pub fn get(&self, id: ColorId) -> Option<Rgb> {
        self.colors.get(id.0 as usize).copied()
    }

    /// Whether `id` names a color of this palette.
    pub fn contains(&self, id: ColorId) -> bool {
        (id.0 as usize) < self.colors.len()
    }

    /// Appends a color and returns its id, even if the color is already present.
    pub fn push(&mut self, rgb: Rgb) -> ColorId {
        self.colors.push(rgb);
        ColorId(self.colors.len() as u32 - 1)
    }

    /// Replaces an entry and returns the previous color, or `None` if `id` is unknown.
    pub fn set(&mut self, id: ColorId, rgb: Rgb) -> Option<Rgb> {
        let slot = self.colors.get_mut(id.0 as usize)?;
        Some(std::mem::replace(slot, rgb))
    }

    /// The id of the first entry equal to `rgb`, if any.
    pub fn find(&self, rgb: Rgb) -> Option<ColorId> {
        self.colors
            .iter()
            .position(|&c| c == rgb)
            .map(|i| ColorId(i as u32))
    }

    /// The id of `rgb`, appending it only when no entry has that color.
    pub fn find_or_push(&mut self, rgb: Rgb) -> ColorId {
        self.find(rgb).unwrap_or_else(|| self.push(rgb))
    }

    /// Keeps the first `len` colors and returns the others, in order; none when the palette
    /// has no more than `len`.
    pub(crate) fn truncate(&mut self, len: usize) -> Vec<Rgb> {
        self.colors.split_off(len.min(self.colors.len()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trip() {
        let rgb = Rgb::from_hex("58a6ff").unwrap();
        assert_eq!(rgb, Rgb::new(0x58, 0xa6, 0xff));
        assert_eq!(rgb.to_hex(), "58a6ff");
    }

    #[test]
    fn from_hex_rejects_bad_input() {
        for bad in ["", "58a6f", "58a6ff0", "gggggg", "+8a6ff", "#58a6f"] {
            assert_eq!(Rgb::from_hex(bad), None, "{bad}");
        }
    }

    #[test]
    fn push_returns_sequential_ids() {
        let mut palette = Palette::new();
        assert!(palette.is_empty());
        assert_eq!(palette.push(Rgb::new(1, 2, 3)), ColorId(0));
        assert_eq!(palette.push(Rgb::new(4, 5, 6)), ColorId(1));
        assert_eq!(palette.len(), 2);
        assert_eq!(palette.get(ColorId(1)), Some(Rgb::new(4, 5, 6)));
        assert_eq!(palette.get(ColorId(2)), None);
    }

    #[test]
    fn find_or_push_reuses_existing() {
        let mut palette = Palette::vga_16();
        assert_eq!(palette.len(), 16);
        let white = palette.find_or_push(Rgb::new(255, 255, 255));
        assert_eq!(white, ColorId(15));
        assert_eq!(palette.find_or_push(Rgb::new(1, 2, 3)), ColorId(16));
        assert_eq!(palette.len(), 17);
    }

    #[test]
    fn resurrect_64_matches_the_published_palette() {
        let palette = Palette::resurrect_64();
        assert_eq!(palette.len(), 64);
        let hex = |i: u32| palette.get(ColorId(i)).unwrap().to_hex();
        assert_eq!(hex(0), "2e222f");
        assert_eq!(hex(9), "ffffff");
        assert_eq!(hex(31), "1ebc73");
        assert_eq!(hex(63), "fdcbb0");
        let mut unique = palette.colors().to_vec();
        unique.sort_by_key(|c| (c.r, c.g, c.b));
        unique.dedup();
        assert_eq!(unique.len(), 64, "no color appears twice");
    }

    #[test]
    fn truncate_returns_the_colors_it_removes() {
        let mut palette = Palette::vga_16();
        let removed = palette.truncate(14);
        assert_eq!(palette.len(), 14);
        assert_eq!(removed, [Rgb::new(255, 255, 85), Rgb::new(255, 255, 255)]);
        assert!(palette.truncate(20).is_empty());
        assert_eq!(palette.len(), 14);
    }

    #[test]
    fn set_returns_previous_and_rejects_unknown() {
        let mut palette = Palette::from_colors(vec![Rgb::new(0, 0, 0)]);
        assert_eq!(
            palette.set(ColorId(0), Rgb::new(9, 9, 9)),
            Some(Rgb::new(0, 0, 0))
        );
        assert_eq!(palette.get(ColorId(0)), Some(Rgb::new(9, 9, 9)));
        assert_eq!(palette.set(ColorId(5), Rgb::new(1, 1, 1)), None);
        assert!(!palette.contains(ColorId(5)));
    }
}
