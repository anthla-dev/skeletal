#![cfg(target_family = "wasm")]
#![expect(
    unsafe_code,
    reason = "this is the only crate that talks to JavaScript, which takes addresses and exported names"
)]

mod door;
mod page;
mod pipes;
mod program;
mod shell;
mod text;
mod wasi;

#[unsafe(no_mangle)]
extern "C" fn start() {
    page::report_panics();
}
