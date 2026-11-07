//! Texts shared by several screens.

use std::borrow::Cow;

use crate::{Lang, Phrase, en, fr};

/// A text that more than one screen shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommonText {
    Apply,
    Cancel,
    Ok,
    Close,
    CloseMark,
    Name,
}

impl Phrase for CommonText {
    fn in_lang(&self, lang: Lang) -> Cow<'static, str> {
        match lang {
            Lang::En => en::common(self),
            Lang::Fr => fr::common(self),
        }
    }
}

crate::phrase_display!(CommonText);
