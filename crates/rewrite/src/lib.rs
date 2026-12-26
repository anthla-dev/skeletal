#![forbid(unsafe_code)]

mod code;
mod cycles;
mod deep;
mod index;
mod instructions;
mod module;
mod null_page;
mod origin;
mod patch;
mod protect;
mod reader;

pub use deep::{ENTER, HOPS, MOST_STACKS, STACK_BYTES, deepen};
pub use origin::{Position, custom_section, trace_back};
pub use protect::{OVERFLOW_FLAG, UNMAPPED, protect};
pub use reader::Malformed;
