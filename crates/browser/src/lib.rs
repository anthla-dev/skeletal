#![forbid(unsafe_code)]

mod inbox;
mod message;
mod news;
mod task;

#[cfg(target_family = "wasm")]
mod real;
#[cfg(not(target_family = "wasm"))]
pub mod stand_in;

#[cfg(target_family = "wasm")]
use real as here;
#[cfg(not(target_family = "wasm"))]
use stand_in as here;

pub use here::{
    Bytes, Memory, Module, Sleep, Text, Worker, has_cache, is_online, load_runner, now_ms, post, runs_exceptions,
    shares_memory, sleep, spawn, switches_stacks, until_idle, until_seen,
};
pub use inbox::Inbox;
pub use message::{Answer, Heard, Kind, Letter, Message};
pub use news::News;
pub use task::{Task, alongside, unless, within};
