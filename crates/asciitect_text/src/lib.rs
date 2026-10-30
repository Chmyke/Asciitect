//! Every text the program shows, behind a typed key. No dependency, no UI.
//!
//! A domain is a file of keys in `keys/` (an enum, one variant per text) and a file of texts in
//! `en/` (a `match` over the keys). A screen holds the key and asks it to `show()` in the current
//! language, so no screen spells a text out.

use std::borrow::Cow;
use std::sync::atomic::{AtomicU8, Ordering};

mod en;
mod keys;

pub use keys::{
    BarText, CommonText, DialogText, EffectText, ErrorText, FileText, FontsText, FormatKind,
    GifDefect, KeyCurve, LayerProperty, LayerText, MirrorAxis, ShortcutText, TimelineText,
    ToolText, WorkshopText,
};

#[cfg(test)]
mod error_tests;

#[cfg(test)]
mod fonts_tests;

#[cfg(test)]
mod file_tests;

#[cfg(test)]
mod dialog_tests;

#[cfg(test)]
mod timeline_tests;

#[cfg(test)]
mod tool_tests;

#[cfg(test)]
mod workshop_tests;

/// A language the interface can speak.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Lang {
    En,
}

impl Lang {
    fn from_u8(value: u8) -> Lang {
        match value {
            x if x == Lang::En as u8 => Lang::En,
            _ => Lang::En,
        }
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(Lang::En as u8);

/// The language texts are shown in. English until `set_lang` says otherwise.
pub fn lang() -> Lang {
    // Only one language exists; a new one adds its arm in `from_u8`.
    Lang::from_u8(CURRENT.load(Ordering::Relaxed))
}

/// Changes the language of every text shown from now on, for the whole process: the program
/// calls it once, at start-up or when the person picks a language. A test must not call it
/// (tests run in parallel and all read `show()`); it asks `in_lang(Lang::X)` instead.
pub fn set_lang(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

/// A key that reads as a text.
pub trait Phrase {
    /// The text in the given language.
    fn in_lang(&self, lang: Lang) -> Cow<'static, str>;

    /// The text in the current language.
    fn show(&self) -> Cow<'static, str> {
        self.in_lang(lang())
    }
}

/// Implements `Display` for a key through `show()`, so a key can go straight into `format!`.
#[macro_export]
macro_rules! phrase_display {
    ($ty:ty) => {
        impl ::std::fmt::Display for $ty {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.write_str(&$crate::Phrase::show(self))
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_is_the_default() {
        assert_eq!(lang(), Lang::En);
    }

    #[test]
    fn show_uses_the_current_language() {
        assert_eq!(CommonText::Cancel.show(), "Cancel");
    }

    #[test]
    fn display_matches_show() {
        assert_eq!(CommonText::Cancel.to_string(), "Cancel");
    }
}
