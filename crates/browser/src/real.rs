mod clock;
mod memory;
mod network;
mod page;
mod text;
mod worker;

pub use clock::{Sleep, now_ms, sleep};
pub use js_sys::WebAssembly::Module;
pub use js_sys::futures::spawn_local as spawn;
pub use memory::Memory;
pub use network::post;
pub use page::{has_cache, is_online, runs_exceptions, shares_memory, switches_stacks, until_idle, until_seen};
pub use text::{Bytes, Text};
pub use worker::{Worker, load_runner};
