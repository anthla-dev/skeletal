#![cfg(target_family = "wasm")]
#![expect(unsafe_code, reason = "JavaScript takes addresses and exported names")]

mod letters;
mod program;
mod shared;

use std::panic;

pub use letters::{NONE, json, letters, reply, reply_json, text, texts, to_json};
pub use program::{Program, answer, steady_clock_ms, stop_program};
pub use shared::SharedMemory;
pub use system::Errno;

#[link(wasm_import_module = "script")]
unsafe extern "C" {
    #[link_name = "failed"]
    fn failed(message: *const u8, length: usize) -> !;
}

#[unsafe(no_mangle)]
extern "C" fn start() {
    panic::set_hook(Box::new(|panic| {
        let message = panic.to_string();
        unsafe { failed(message.as_ptr(), message.len()) }
    }));
}
