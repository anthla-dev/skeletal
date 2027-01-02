use std::cell::RefCell;
use std::rc::Rc;

use pipe::{Shared, Word};

const WORD_BYTES: usize = 4;

#[derive(Debug, Clone, Default)]
pub struct Memory(Rc<RefCell<Vec<u8>>>);

impl From<&[u8]> for Memory {
    fn from(bytes: &[u8]) -> Self {
        Self(Rc::new(RefCell::new(bytes.to_vec())))
    }
}

impl Memory {
    pub fn shared(size: u32) -> Self {
        Self(Rc::new(RefCell::new(vec![0; size as usize])))
    }

    pub fn bytes(&self) -> Vec<u8> {
        self.0.borrow().clone()
    }
}

impl Shared for Memory {
    fn size(&self) -> u32 {
        u32::try_from(self.0.borrow().len()).unwrap_or(u32::MAX)
    }

    fn load(&self, word: Word) -> u32 {
        let mut bytes = [0; WORD_BYTES];
        self.read(word.index() * u32::BITS / u8::BITS, &mut bytes);
        u32::from_le_bytes(bytes)
    }

    fn store(&self, word: Word, value: u32) {
        self.write(word.index() * u32::BITS / u8::BITS, &value.to_le_bytes());
    }

    fn add(&self, word: Word, value: u32) -> u32 {
        let before = self.load(word);
        self.store(word, before.wrapping_add(value));
        before
    }

    fn sleep_while(&self, _word: Word, _value: u32) {}

    fn wake(&self, _word: Word) {}

    fn read(&self, at: u32, into: &mut [u8]) {
        if let Some(from) = self.0.borrow().get(at as usize..at as usize + into.len()) {
            into.copy_from_slice(from);
        }
    }

    fn write(&self, at: u32, from: &[u8]) {
        if let Some(into) = self.0.borrow_mut().get_mut(at as usize..at as usize + from.len()) {
            into.copy_from_slice(from);
        }
    }
}
