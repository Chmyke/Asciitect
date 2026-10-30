//! The English table: for each domain, a `match` with no catch-all arm, so a new key does not
//! compile until it has its text.

mod bars;
mod common;
mod dialogs;
mod effects;
mod errors;
mod file;
mod fonts;
mod layer;
mod shortcuts;
mod timeline;
mod tools;
mod workshop;

pub(crate) use bars::bars;
pub(crate) use common::common;
pub(crate) use dialogs::dialogs;
pub(crate) use effects::effects;
pub(crate) use errors::errors;
pub(crate) use file::file;
pub(crate) use fonts::fonts;
pub(crate) use layer::layer;
pub(crate) use shortcuts::shortcuts;
pub(crate) use timeline::timeline;
pub(crate) use tools::tools;
pub(crate) use workshop::workshop;
