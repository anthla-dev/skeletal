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
mod sample;

pub use deep::{EARLY_PAGES, HOPS, MOST_STACKS, STACK_BYTES, deepen};
pub use module::PAGE_BYTES;
pub use origin::{Changes, Position, copy, custom_section, trace_back};
pub use protect::{OVERFLOW_FLAG, UNMAPPED, protect};
pub use reader::Malformed;
pub use sample::{FUEL, SAMPLER, block_from, sample};
