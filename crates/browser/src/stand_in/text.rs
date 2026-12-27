use std::cell::Cell;
use std::rc::Rc;

thread_local! {
    static READ: Cell<u32> = const { Cell::new(0) };
}

pub fn texts_read() -> u32 {
    READ.get()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text(Rc<str>);

impl From<&str> for Text {
    fn from(text: &str) -> Self {
        Self(text.into())
    }
}

impl Text {
    pub fn is_blank(&self) -> bool {
        self.0.trim().is_empty()
    }

    pub fn as_file(&self) -> Self {
        let text = self.0.replace("\r\n", "\n");
        Self(if text.is_empty() || text.ends_with('\n') { text } else { text + "\n" }.into())
    }

    pub fn read(&self) -> String {
        READ.set(READ.get() + 1);
        String::from(&*self.0)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bytes(Rc<[u8]>);

impl From<&[u8]> for Bytes {
    fn from(bytes: &[u8]) -> Self {
        Self(bytes.into())
    }
}

impl Bytes {
    pub fn first(&self, most: u32) -> Vec<u8> {
        self.0.iter().copied().take(most as usize).collect()
    }
}
