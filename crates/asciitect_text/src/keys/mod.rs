//! The keys: one enum per domain, one variant per visible text. A variant carries the values
//! its text needs; the table of each language decides how they read.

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

pub use bars::BarText;
pub use common::CommonText;
pub use dialogs::DialogText;
pub use effects::EffectText;
pub use errors::{ErrorText, FormatKind, GifDefect, MirrorAxis};
pub use file::FileText;
pub use fonts::FontsText;
pub use layer::{LayerProperty, LayerText};
pub use shortcuts::ShortcutText;
pub use timeline::{KeyCurve, TimelineText};
pub use tools::ToolText;
pub use workshop::WorkshopText;
