use js_sys::Array;
use wasm_bindgen::prelude::*;

use super::text::Text;

#[wasm_bindgen(raw_module = "../page/browser.js")]
extern "C" {
    #[wasm_bindgen(js_name = keepWork)]
    fn keep_work(texts: &Array);
    #[wasm_bindgen(js_name = keptWork)]
    fn kept_work() -> Array;
    #[wasm_bindgen(js_name = bookmarkAddress)]
    pub fn bookmark(link: &str) -> String;
}

pub fn keep(work: &[Text]) {
    keep_work(&work.iter().map(|Text(text)| text).collect());
}

pub fn kept() -> Vec<Text> {
    kept_work().iter().map(|text| Text(text.unchecked_into())).collect()
}
