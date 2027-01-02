#![forbid(unsafe_code)]

mod language;
mod pieces;
mod script;

pub use language::Language;
pub use pieces::{Piece, lines_with_comments, pieces, words};
pub use script::{Import, Script, Way};
