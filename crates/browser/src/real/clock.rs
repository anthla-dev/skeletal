use std::pin::Pin;
use std::task::{Context, Poll};

use js_sys::futures::JsFuture;
use js_sys::{Function, Promise};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = performance, js_name = now)]
    pub fn now_ms() -> f64;
    #[wasm_bindgen(js_name = setTimeout)]
    fn set_timeout(act: &Function, ms: f64) -> JsValue;
    #[wasm_bindgen(js_name = clearTimeout)]
    fn clear_timeout(timer: &JsValue);
}

#[derive(Debug)]
pub struct Sleep {
    timer: JsValue,
    ends: JsFuture,
}

pub fn sleep(ms: f64) -> Sleep {
    let mut timer = JsValue::UNDEFINED;
    let ends = Promise::new(&mut |end, _| timer = set_timeout(&end, ms));
    Sleep { timer, ends: ends.into() }
}

impl Future for Sleep {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        Pin::new(&mut self.ends).poll(context).map(drop)
    }
}

impl Drop for Sleep {
    fn drop(&mut self) {
        clear_timeout(&self.timer);
    }
}
