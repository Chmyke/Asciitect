//! Fonts for the unit tests of this crate.

use asciitect_core::Font;

/// A font whose glyphs are 8 pixels wide and 16 high, with the printable ASCII characters at
/// their code points: the library's "VGA 8×16", found by its name.
pub(crate) fn tall_font() -> Font {
    asciitect_io::builtin_fonts()
        .iter()
        .find(|entry| entry.name == "VGA 8×16")
        .expect("the library has the VGA 8×16 font")
        .font
        .clone()
}
