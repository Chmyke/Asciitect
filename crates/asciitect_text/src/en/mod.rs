//! The English table: for each domain, a `match` with no catch-all arm, so a new key does not
//! compile until it has its text.

mod common;
mod errors;
mod file;
mod fonts;

pub(crate) use common::common;
pub(crate) use errors::errors;
pub(crate) use file::file;
pub(crate) use fonts::fonts;
