//! The release notes the program shows (Help, What's new). `changelog.json` is their one
//! source: `scripts/changelog.mjs write` turns it into `release_notes.rs`, and its `check`, run
//! by `verify.ps1`, refuses a copy that is not up to date.

use crate::{DialogText, Lang, lang};

/// The mark of an item of a release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseTag {
    New,
    Fixed,
}

impl ReleaseTag {
    /// The word written before the item.
    pub fn text(self) -> DialogText {
        match self {
            ReleaseTag::New => DialogText::ReleaseNew,
            ReleaseTag::Fixed => DialogText::ReleaseFixed,
        }
    }
}

/// One thing a release changed, in every language.
#[derive(Debug)]
pub struct ReleaseItem {
    pub tag: Option<ReleaseTag>,
    pub(crate) en: &'static str,
    pub(crate) fr: &'static str,
}

impl ReleaseItem {
    /// The sentence in the current language.
    pub fn text(&self) -> &'static str {
        match lang() {
            Lang::En => self.en,
            Lang::Fr => self.fr,
        }
    }
}

/// A version, its date and what it changed; no item for a release with nothing visible.
#[derive(Debug)]
pub struct Release {
    pub version: &'static str,
    pub date: &'static str,
    pub items: &'static [ReleaseItem],
}

impl Release {
    /// The title the list shows above its items.
    pub fn title(&self) -> DialogText {
        DialogText::ReleaseTitle {
            version: self.version.to_owned(),
            date: self.date.to_owned(),
        }
    }
}

/// Every release, newest first.
pub fn releases() -> &'static [Release] {
    crate::release_notes::RELEASES
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Phrase, with_lang};

    #[test]
    fn the_newest_release_comes_first_and_speaks_both_languages() {
        let newest = &releases()[0];
        assert!(!newest.items.is_empty());
        let item = &newest.items[0];
        assert_eq!(with_lang(Lang::En, || item.text()), item.en);
        assert_eq!(with_lang(Lang::Fr, || item.text()), item.fr);
        assert_ne!(item.en, item.fr);
    }

    #[test]
    fn the_title_joins_version_and_date() {
        let release = Release {
            version: "1.2.3",
            date: "2026-01-02",
            items: &[],
        };
        assert_eq!(release.title().in_lang(Lang::Fr), "1.2.3 · 2026-01-02");
    }
}
