use js_sys::JsString;
use source::enclosing;
use statement::{read, read_link};
use wasm_bindgen::prelude::*;

use crate::script::to_script;

#[wasm_bindgen(js_name = scopesAt, unchecked_return_type = "Scope[]")]
pub fn scopes_at(source: &JsString, offset: u32) -> JsValue {
    to_script(&enclosing(&String::from(source.slice(0, offset))))
}

#[wasm_bindgen(js_name = readStatement, unchecked_return_type = "Statement | null")]
pub fn read_statement(copied: &str) -> JsValue {
    to_script(&read(copied))
}

#[wasm_bindgen(js_name = readLink, unchecked_return_type = "Statement | null")]
pub fn read_link_after(hash: &str) -> JsValue {
    to_script(&read_link(hash))
}
