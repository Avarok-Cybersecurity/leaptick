//! Formats of your own: [`Format`] describes one, [`Formatter`] writes an epoch in it.
pub mod consts;
pub mod format;
pub mod formatter;

pub use format::Format;
pub use formatter::Formatter;
