#![forbid(unsafe_code)]

mod build;
mod bundle;
mod driver;
mod flags;
mod tools;

pub use build::{Build, Built, End, Needs, Order, Program};
pub use bundle::{bundle, unbundle};
pub use driver::{Answers, Command};
pub use flags::{CLANGD_FOLDER, Piece, clangd, pieces, questions};
pub use tools::{
    ANSWERS, CLANG, EXCEPTIONS, FAST_IO, LIBRARIES, LIBRARIES_WITH_EXCEPTIONS, PB_DS, STANDARD_HEADERS, SYSTEM,
    TESTLIB, Toolbox,
};
