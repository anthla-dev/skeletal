#![forbid(unsafe_code)]

mod editing;
mod element;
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

pub use editing::{Asked, Edited};
pub use element::{Held, Rectangle};
pub use here::{
    Answers, Bytes, Download, Editor, Editors, Event, File, Json, Listener, Memory, Module, Node, Screen, Sleep, Text,
    Worker, address_hash, ask, bookmark, forget_address_hash, has_cache, has_focus, is_online, keep, kept,
    listen_to_page, load_runner, now_ms, origin, pick_file, platform, post, runs_exceptions, say, shares_memory, sleep,
    spawn, switches_stacks, until_idle, until_seen, window_size,
};
pub use inbox::Inbox;
pub use message::{Answer, Heard, Kind, Letter, Message};
pub use news::News;
pub use task::{Task, alongside, unless, within};
