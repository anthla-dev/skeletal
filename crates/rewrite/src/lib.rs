#![forbid(unsafe_code)]

mod code;
mod cycles;
mod deep;
mod index;
mod instructions;
mod module;
mod origin;
mod patch;
mod reader;
mod stack;

pub use deep::{ENTER, HOPS, MOST_STACKS, STACK_BYTES, deepen};
pub use origin::{Position, custom_section, trace_back};
pub use reader::Malformed;
pub use stack::{OVERFLOW_FLAG, check_stack};
