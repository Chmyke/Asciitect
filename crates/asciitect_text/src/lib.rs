//! Every text the program shows, behind a typed key. No dependency, no UI.
//!
//! A domain is a file of keys in `keys/` (an enum, one variant per text) and a file of texts in
//! `en/` (a `match` over the keys). A screen holds the key and asks it to `show()` in the current
//! language, so no screen spells a text out.

use std::borrow::Cow;
use std::cell::Cell;
use std::sync::atomic::{AtomicU8, Ordering};

mod en;
mod fr;
mod keys;
mod release;
mod release_notes;

pub use keys::{
    BarText, CommonText, DialogText, EffectText, ErrorText, FileText, FontsText, FormatKind,
    GifDefect, KeyCurve, LayerProperty, LayerText, MirrorAxis, ShortcutText, TimelineText,
    ToolText, WorkshopText,
};
pub use release::{Release, ReleaseItem, ReleaseTag, releases};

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
    Fr,
}

impl Lang {
    /// Every language, in the order a list offers them.
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Fr];

    fn from_u8(value: u8) -> Lang {
        match value {
            x if x == Lang::Fr as u8 => Lang::Fr,
            _ => Lang::En,
        }
    }

    /// The code that stores the language: in the preferences, from the installer.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en", // text-ok
            Lang::Fr => "fr", // text-ok
        }
    }

    /// The language a stored code names, if it is one of ours.
    pub fn from_code(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|lang| lang.code() == code)
    }

    /// The language for a locale of the system or the browser (`fr-CA`, `fr_FR.UTF-8`, `en-US`):
    /// French for any French, English for everything else.
    pub fn from_locale(locale: &str) -> Lang {
        let lower = locale.trim().to_ascii_lowercase();
        if lower.starts_with("fr") {
            Lang::Fr
        } else {
            Lang::En
        } // text-ok
    }

    /// The name of the language in the language itself, whatever language is current: a list of
    /// languages must stay readable to someone who does not read the current one.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",  // text-ok
            Lang::Fr => "Français", // text-ok
        }
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(Lang::En as u8);

thread_local! {
    /// A language for this thread only, set by `with_lang`: tests run in parallel and must not
    /// change the language of each other.
    static OVERRIDE: Cell<Option<Lang>> = const { Cell::new(None) };
}

/// The language texts are shown in: the one of `with_lang` on this thread, else the one of the
/// process. English until `set_lang` says otherwise.
pub fn lang() -> Lang {
    OVERRIDE
        .with(Cell::get)
        .unwrap_or_else(|| Lang::from_u8(CURRENT.load(Ordering::Relaxed)))
}

/// Changes the language of every text shown from now on, for the whole process and all its
/// threads (a file read or an export on a worker thread speaks it too): the program calls it at
/// start-up and when the person picks a language. A test must not call it (tests run in
/// parallel and all read `show()`); it runs under `with_lang` instead.
pub fn set_lang(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

/// Runs `f` with `lang` as the language of this thread, then puts the previous one back, even
/// if `f` panics. Other threads keep theirs.
pub fn with_lang<R>(lang: Lang, f: impl FnOnce() -> R) -> R {
    struct Restore(Option<Lang>);
    impl Drop for Restore {
        fn drop(&mut self) {
            OVERRIDE.with(|cell| cell.set(self.0));
        }
    }
    let _restore = Restore(OVERRIDE.with(|cell| cell.replace(Some(lang))));
    f()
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
    fn a_french_locale_gives_french_and_any_other_english() {
        assert_eq!(Lang::from_locale("fr-CA"), Lang::Fr);
        assert_eq!(Lang::from_locale("FR"), Lang::Fr);
        assert_eq!(Lang::from_locale("fr_FR.UTF-8"), Lang::Fr);
        assert_eq!(Lang::from_locale("en-US"), Lang::En);
        assert_eq!(Lang::from_locale("de"), Lang::En);
        assert_eq!(Lang::from_locale(""), Lang::En);
    }

    #[test]
    fn a_code_names_one_of_our_languages_or_none() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_code(lang.code()), Some(lang));
        }
        assert_eq!(Lang::from_code("de"), None);
        assert_eq!(Lang::from_code("FR"), None);
    }

    #[test]
    fn with_lang_holds_for_this_thread_only_and_then_lets_go() {
        let (inside, other) = with_lang(Lang::Fr, || {
            let other = std::thread::spawn(lang).join().unwrap();
            (lang(), other)
        });
        assert_eq!(inside, Lang::Fr);
        assert_eq!(other, Lang::En);
        assert_eq!(lang(), Lang::En);
    }

    #[test]
    fn with_lang_lets_go_after_a_panic() {
        let caught = std::panic::catch_unwind(|| with_lang(Lang::Fr, || panic!("on purpose")));
        assert!(caught.is_err());
        assert_eq!(lang(), Lang::En);
    }

    #[test]
    fn display_matches_show() {
        assert_eq!(CommonText::Cancel.to_string(), "Cancel");
    }
}
