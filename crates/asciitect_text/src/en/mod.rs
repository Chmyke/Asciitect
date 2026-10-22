//! The English table: for each domain, a `match` with no catch-all arm, so a new key does not
//! compile until it has its text.

mod bars;
mod common;
mod dialogs;
mod errors;
mod file;
mod fonts;
mod shortcuts;

pub(crate) use bars::bars;
pub(crate) use common::common;
pub(crate) use dialogs::dialogs;
pub(crate) use errors::errors;
pub(crate) use file::file;
pub(crate) use fonts::fonts;
pub(crate) use shortcuts::shortcuts;
