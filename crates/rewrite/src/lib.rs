#![forbid(unsafe_code)]

mod code;
mod cycles;
mod deep;
mod index;
mod instructions;
mod marks;
mod module;
mod null_page;
mod origin;
mod patch;
mod protect;
mod reader;
mod sample;
mod split;

pub use deep::{EARLY_PAGES, HOPS, MOST_STACKS, STACK_BYTES, deepen};
pub use marks::{MARKS, function_sizes, mark};
pub use module::PAGE_BYTES;
pub use origin::{Changes, Position, copy, custom_section, trace_back};
pub use protect::{OVERFLOW_FLAG, UNMAPPED, protect};
pub use reader::Malformed;
pub use sample::{FUEL, SAMPLER, block_from, sample};
pub use split::{Parts, split};
