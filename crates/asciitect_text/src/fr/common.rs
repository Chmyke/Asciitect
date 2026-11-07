//! French texts shared by several screens.

use std::borrow::Cow;

use crate::CommonText;

pub(crate) fn common(t: &CommonText) -> Cow<'static, str> {
    Cow::Borrowed(match t {
        CommonText::Apply => "Appliquer",
        CommonText::Cancel => "Annuler",
        CommonText::Ok => "OK",
        CommonText::Close => "Fermer",
        CommonText::CloseMark => "×",
        CommonText::Name => "Nom",
    })
}
