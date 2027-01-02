use js_sys::futures::JsFuture;
use js_sys::{Function, Promise, Reflect, Uint8Array, WebAssembly, global};
use wasm_bindgen::prelude::*;
use web_sys::{IdleRequestOptions, VisibilityState, window};

use super::sleep;

const HOLDS_AN_EXCEPTION: [u8; 26] =
    [0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 4, 1, 0x60, 0, 0, 3, 2, 1, 0, 10, 6, 1, 4, 1, 1, 0x69, 0x0b];

fn knows(object: &JsValue, name: &str) -> bool {
    Reflect::has(object, &name.into()).unwrap_or(false)
}

pub fn is_online() -> bool {
    window().is_none_or(|page| page.navigator().on_line())
}

pub fn runs_exceptions() -> bool {
    WebAssembly::validate(&Uint8Array::from(HOLDS_AN_EXCEPTION.as_slice())).unwrap_or(false)
}

pub fn switches_stacks() -> bool {
    Reflect::get(&global(), &"WebAssembly".into()).is_ok_and(|web_assembly| knows(&web_assembly, "promising"))
}

pub fn shares_memory() -> bool {
    knows(&global(), "SharedArrayBuffer")
}

pub async fn has_cache(name: &str) -> bool {
    let Some(caches) = window().and_then(|page| page.caches().ok()) else { return false };
    JsFuture::from(caches.has(name)).await.is_ok_and(|has| has == JsValue::TRUE)
}

pub async fn until_seen() {
    let Some(document) = window().and_then(|page| page.document()) else { return };
    while document.visibility_state() != VisibilityState::Visible {
        let changes = Promise::new(&mut |change, _| document.set_onvisibilitychange(Some(&change)));
        let _ = JsFuture::from(changes).await;
        document.set_onvisibilitychange(None);
    }
}

pub async fn until_idle(longest_ms: u32) {
    let Some(page) = window().filter(|page| knows(page, "requestIdleCallback")) else {
        return sleep(longest_ms.into()).await;
    };
    let options = IdleRequestOptions::new();
    options.set_timeout(longest_ms);
    let ask = |idle: Function, _| drop(page.request_idle_callback_with_options(&idle, &options));
    let _ = JsFuture::from(Promise::new(&mut { ask })).await;
}
