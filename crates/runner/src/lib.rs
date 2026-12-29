#![cfg(target_family = "wasm")]
#![expect(unsafe_code, reason = "JavaScript takes addresses and exported names")]

mod run;
mod script;
mod wasi;
