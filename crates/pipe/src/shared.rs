use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Word(pub(crate) u32);

impl Word {
    pub const fn index(self) -> u32 {
        self.0
    }
}

pub(crate) const WORD_BYTES: u32 = 4;

pub trait Shared {
    fn size(&self) -> u32;
    fn load(&self, word: Word) -> u32;
    fn store(&self, word: Word, value: u32);
    fn add(&self, word: Word, value: u32) -> u32;
    fn sleep_while(&self, word: Word, value: u32);
    fn wake(&self, word: Word);
    fn read(&self, at: u32, into: &mut [u8]);
    fn write(&self, at: u32, from: &[u8]);
}

macro_rules! through_a_pointer {
    ($($pointer:ty),*) => {$(
        impl<S: Shared + ?Sized> Shared for $pointer {
            fn size(&self) -> u32 {
                S::size(self)
            }

            fn load(&self, word: Word) -> u32 {
                S::load(self, word)
            }

            fn store(&self, word: Word, value: u32) {
                S::store(self, word, value);
            }

            fn add(&self, word: Word, value: u32) -> u32 {
                S::add(self, word, value)
            }

            fn sleep_while(&self, word: Word, value: u32) {
                S::sleep_while(self, word, value);
            }

            fn wake(&self, word: Word) {
                S::wake(self, word);
            }

            fn read(&self, at: u32, into: &mut [u8]) {
                S::read(self, at, into);
            }

            fn write(&self, at: u32, from: &[u8]) {
                S::write(self, at, from);
            }
        }
    )*};
}

through_a_pointer!(&S, Arc<S>);
