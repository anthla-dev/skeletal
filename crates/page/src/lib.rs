#![cfg(target_family = "wasm")]
#![forbid(unsafe_code)]
#![expect(unreachable_pub, reason = "what JavaScript calls has to be public")]

mod help;
mod problem;
mod runs;
mod script;
mod shell;
mod text;

use std::panic;

use wasm_bindgen::prelude::*;
use wasm_bindgen::throw_str;

#[wasm_bindgen(start)]
fn start() {
    panic::set_hook(Box::new(|panic| throw_str(&format!("the engine failed: {panic}"))));
}
