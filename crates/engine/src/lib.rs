#![cfg(target_family = "wasm")]
#![expect(unsafe_code, reason = "JavaScript takes addresses and exported names")]

mod pipes;
mod shell;
mod text;
