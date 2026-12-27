use js_sys::{Atomics, Int32Array, Object, SharedArrayBuffer, Uint8Array};
use pipe::{Shared, Word};
use wasm_bindgen::prelude::*;

#[derive(Debug, Clone)]
pub struct Memory(pub(super) Object);

impl From<JsValue> for Memory {
    fn from(buffer: JsValue) -> Self {
        Self(buffer.unchecked_into())
    }
}

impl Memory {
    pub fn shared(size: u32) -> Self {
        Self(SharedArrayBuffer::new(size).into())
    }

    fn words(&self) -> Int32Array {
        Int32Array::new(&self.0)
    }

    fn part(&self, at: u32, length: usize) -> Uint8Array {
        Uint8Array::new_with_byte_offset_and_length(&self.0, at, u32::try_from(length).unwrap_or(0))
    }
}

impl Shared for Memory {
    fn size(&self) -> u32 {
        Uint8Array::new(&self.0).length()
    }

    fn load(&self, word: Word) -> u32 {
        Atomics::load(&self.words(), word.index()).map_or(0, i32::cast_unsigned)
    }

    fn store(&self, word: Word, value: u32) {
        let _ = Atomics::store(&self.words(), word.index(), value.cast_signed());
    }

    fn add(&self, word: Word, value: u32) -> u32 {
        Atomics::add(&self.words(), word.index(), value.cast_signed()).map_or(0, i32::cast_unsigned)
    }

    fn sleep_while(&self, _word: Word, _value: u32) {}

    fn wake(&self, word: Word) {
        let _ = Atomics::notify(&self.words(), word.index());
    }

    fn read(&self, at: u32, into: &mut [u8]) {
        self.part(at, into.len()).copy_to(into);
    }

    fn write(&self, at: u32, from: &[u8]) {
        self.part(at, from.len()).copy_from(from);
    }
}
