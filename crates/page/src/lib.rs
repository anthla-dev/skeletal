#![cfg(target_family = "wasm")]
#![forbid(unsafe_code)]

use std::cell::{Cell, RefCell};
use std::panic;
use std::rc::Rc;

use browser::Node;
use interface::App;
use view::Page;
use wasm_bindgen::prelude::*;
use wasm_bindgen::throw_str;

thread_local! {
    static PAGE: RefCell<Option<Rc<Page<App>>>> = const { RefCell::new(None) };
    static HAS_PANICKED: Cell<bool> = const { Cell::new(false) };
}

fn watch_for_panics() {
    panic::set_hook(Box::new(|panic| {
        HAS_PANICKED.set(true);
        throw_str(&format!("the engine failed: {panic}"));
    }));
}

#[wasm_bindgen]
pub fn start(root: &Node, clang_version: &str) {
    watch_for_panics();
    PAGE.set(Some(interface::start(root, clang_version)));
}

#[wasm_bindgen(js_name = startAgain)]
pub fn start_again(root: &Node, clang_version: &str, message: String) {
    watch_for_panics();
    PAGE.set(Some(interface::start_again(root, clang_version, message)));
}

#[wasm_bindgen(js_name = isBroken)]
pub fn is_broken() -> bool {
    HAS_PANICKED.get() || PAGE.with_borrow(|page| page.as_ref().is_some_and(|page| page.is_busy()))
}
