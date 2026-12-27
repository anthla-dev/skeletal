use std::ops::ControlFlow;

use js_sys::{JSON, JsString, RegExp, Uint8Array};
use wasm_bindgen::prelude::*;

const PIECE: u32 = 64 * 1024;
const MOST_BYTES_OF_A_UNIT: usize = 3;

#[wasm_bindgen]
extern "C" {
    type TextEncoder;
    #[wasm_bindgen(constructor)]
    fn new() -> TextEncoder;
    #[wasm_bindgen(method, js_name = encodeInto)]
    fn encode_into(this: &TextEncoder, text: &JsString, into: &mut [u8]) -> Encoded;

    type Encoded;
    #[wasm_bindgen(method, getter)]
    fn written(this: &Encoded) -> usize;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Text(pub(super) JsString);

impl From<&str> for Text {
    fn from(text: &str) -> Self {
        Self(text.into())
    }
}

impl From<JsString> for Text {
    fn from(text: JsString) -> Self {
        Self(text)
    }
}

impl Default for Text {
    fn default() -> Self {
        Self::from("")
    }
}

fn whole_letters(text: &JsString, at: u32) -> u32 {
    let is_between = |unit: f64, first: u32| (0.0..1024.0).contains(&(unit - f64::from(first)));
    let is_inside =
        at > 0 && is_between(text.char_code_at(at), 0xDC00) && is_between(text.char_code_at(at - 1), 0xD800);
    if is_inside { at - 1 } else { at }
}

impl Text {
    fn length(&self) -> u32 {
        self.0.length()
    }

    fn at(&self, units: usize) -> u32 {
        whole_letters(&self.0, u32::try_from(units).unwrap_or(u32::MAX).min(self.length()))
    }

    pub fn units(&self) -> usize {
        self.length() as usize
    }

    pub fn is_empty(&self) -> bool {
        self.length() == 0
    }

    pub fn is_blank(&self) -> bool {
        self.0.trim().length() == 0
    }

    pub fn first_units(&self, most: usize) -> Self {
        if self.units() <= most { self.clone() } else { Self(self.0.slice(0, self.at(most))) }
    }

    pub fn after_units(&self, count: usize) -> Self {
        Self(self.0.slice(self.at(count), self.length()))
    }

    pub fn join(&self, more: &Self) -> Self {
        Self(self.0.concat(&more.0))
    }

    pub fn last_newline(&self, before: usize) -> Option<usize> {
        let last = i32::try_from(before).unwrap_or(i32::MAX);
        usize::try_from(self.0.last_index_of("\n", last)).ok()
    }

    pub fn unix_newlines(&self) -> Self {
        Self(self.0.replace_by_pattern(&RegExp::new("\r\n?", "g"), "\n"))
    }

    pub fn as_file(&self) -> Self {
        let text = self.0.replace_by_pattern(&RegExp::new("\r\n", "g"), "\n");
        let is_whole = text.length() == 0 || text.ends_with("\n", text.length().cast_signed());
        Self(if is_whole { text } else { text.concat(&"\n".into()) })
    }

    pub fn as_json(&self) -> Self {
        Self(JSON::stringify(&self.0).unwrap_or_default())
    }

    pub fn read(&self) -> String {
        String::from(&self.0)
    }

    pub fn read_in_pieces(&self, mut take: impl FnMut(&[u8]) -> ControlFlow<()>) {
        let (encoder, end) = (TextEncoder::new(), self.length());
        let mut bytes = vec![0; MOST_BYTES_OF_A_UNIT * PIECE.min(end) as usize];
        let mut start = 0;
        while start < end {
            let next = self.at((start + PIECE).min(end) as usize);
            let written = encoder.encode_into(&self.0.slice(start, next), &mut bytes).written();
            if take(bytes.get(..written).unwrap_or_default()).is_break() {
                return;
            }
            start = next;
        }
    }
}

#[derive(Debug, Clone)]
pub struct Bytes(pub(super) Uint8Array);

impl From<&[u8]> for Bytes {
    fn from(bytes: &[u8]) -> Self {
        Self(bytes.into())
    }
}

impl Default for Bytes {
    fn default() -> Self {
        Self::from([].as_slice())
    }
}

impl Bytes {
    pub fn first(&self, most: u32) -> Vec<u8> {
        self.0.subarray(0, most).to_vec()
    }
}
