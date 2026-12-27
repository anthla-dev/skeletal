use std::cell::{Cell, RefCell};

use super::event::happens_to_page;

thread_local! {
    static SAID: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static SAYS_YES: Cell<bool> = const { Cell::new(true) };
    static SIZE: Cell<(f64, f64)> = const { Cell::new((1440.0, 900.0)) };
    static HASH: RefCell<String> = const { RefCell::new(String::new()) };
    static PLATFORM: RefCell<String> = RefCell::new("Linux x86_64".into());
}

pub fn say(message: &str) {
    SAID.with_borrow_mut(|said| said.push(message.into()));
}

pub fn ask(question: &str) -> bool {
    say(question);
    SAYS_YES.get()
}

pub fn said() -> Vec<String> {
    SAID.take()
}

pub fn answer(is_yes: bool) {
    SAYS_YES.set(is_yes);
}

pub fn window_size() -> (f64, f64) {
    SIZE.get()
}

pub fn resize(width: f64, height: f64) {
    SIZE.set((width, height));
    happens_to_page("resize");
}

pub fn origin() -> String {
    "https://skeletal.test".into()
}

pub fn address_hash() -> String {
    HASH.with_borrow(Clone::clone)
}

pub fn visit(hash: &str) {
    HASH.replace(hash.into());
}

pub fn forget_address_hash() {
    HASH.take();
}

pub fn platform() -> String {
    PLATFORM.with_borrow(Clone::clone)
}

pub fn run_on(platform: &str) {
    PLATFORM.replace(platform.into());
}
