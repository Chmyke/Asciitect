//! ROLE: The colour math of the engine, which is the core's (`asciitect_core::oklab`): sRGB to
//! linear light and back, OKLab, and the hand-written power and cube root, under the names the
//! engine has always used.
//! INVARIANTS: Nothing is computed here, so the conversion and the filters measure colours alike.

pub(crate) use asciitect_core::oklab::{
    from_oklab, linear_to_srgb, pow, srgb_to_linear_table, to_oklab,
};

/// What only the tests of the engine read.
#[cfg(test)]
pub(crate) use asciitect_core::oklab::srgb_to_linear;
