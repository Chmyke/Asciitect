//! The keys: one enum per domain, one variant per visible text. A variant carries the values
//! its text needs; the table of each language decides how they read.

mod common;
mod errors;

pub use common::CommonText;
pub use errors::ErrorText;
