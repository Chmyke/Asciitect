//! English texts shared by several screens.

use std::borrow::Cow;

use crate::CommonText;

pub(crate) fn common(t: &CommonText) -> Cow<'static, str> {
    Cow::Borrowed(match t {
        CommonText::Apply => "Apply",
        CommonText::Cancel => "Cancel",
        CommonText::Ok => "OK",
        CommonText::Close => "Close",
        CommonText::CloseMark => "×",
        CommonText::Name => "Name",
    })
}
