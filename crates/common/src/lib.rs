#![forbid(unsafe_code)]

pub mod files;
pub mod limits;
pub mod number;
pub mod text;

pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
