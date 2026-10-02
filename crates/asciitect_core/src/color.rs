/// An opaque 24-bit color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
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

    pub fn to_hex(self) -> String {
        format!("{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

/// Index of a color in the document palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ColorId(pub u32);

/// The document colors. Entries are appended and edited, never removed,
/// so a `ColorId` stays valid for the life of the document.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Palette {
    colors: Vec<Rgb>,
}

const DEFAULT_16: [(u8, u8, u8); 16] = [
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

impl Palette {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_colors(colors: Vec<Rgb>) -> Self {
        Self { colors }
    }

    /// The classic 16 text-mode colors, black first and white last.
    pub fn default_16() -> Self {
        Self::from_colors(
            DEFAULT_16
                .iter()
                .map(|&(r, g, b)| Rgb::new(r, g, b))
                .collect(),
        )
    }

    pub fn len(&self) -> usize {
        self.colors.len()
    }

    pub fn is_empty(&self) -> bool {
        self.colors.is_empty()
    }

    pub fn colors(&self) -> &[Rgb] {
        &self.colors
    }

    pub fn get(&self, id: ColorId) -> Option<Rgb> {
        self.colors.get(id.0 as usize).copied()
    }

    pub fn contains(&self, id: ColorId) -> bool {
        (id.0 as usize) < self.colors.len()
    }

    pub fn push(&mut self, rgb: Rgb) -> ColorId {
        self.colors.push(rgb);
        ColorId(self.colors.len() as u32 - 1)
    }

    /// Replaces an entry and returns the previous color, or `None` if `id` is unknown.
    pub fn set(&mut self, id: ColorId, rgb: Rgb) -> Option<Rgb> {
        let slot = self.colors.get_mut(id.0 as usize)?;
        Some(std::mem::replace(slot, rgb))
    }

    pub fn find(&self, rgb: Rgb) -> Option<ColorId> {
        self.colors
            .iter()
            .position(|&c| c == rgb)
            .map(|i| ColorId(i as u32))
    }

    pub fn find_or_push(&mut self, rgb: Rgb) -> ColorId {
        self.find(rgb).unwrap_or_else(|| self.push(rgb))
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
        let mut palette = Palette::default_16();
        assert_eq!(palette.len(), 16);
        let white = palette.find_or_push(Rgb::new(255, 255, 255));
        assert_eq!(white, ColorId(15));
        assert_eq!(palette.find_or_push(Rgb::new(1, 2, 3)), ColorId(16));
        assert_eq!(palette.len(), 17);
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
