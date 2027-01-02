use std::cell::Cell;
use std::ops::ControlFlow;
use std::rc::Rc;

use common::text::{first_units, units, unix_newlines};

const PIECE_UNITS: usize = 5;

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

impl Default for Text {
    fn default() -> Self {
        Self::from("")
    }
}

impl Text {
    pub fn units(&self) -> usize {
        units(&self.0)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn is_blank(&self) -> bool {
        self.0.trim().is_empty()
    }

    pub fn first_units(&self, most: usize) -> Self {
        Self::from(first_units(&self.0, most))
    }

    pub fn after_units(&self, count: usize) -> Self {
        Self::from(self.0.strip_prefix(first_units(&self.0, count)).unwrap_or_default())
    }

    pub fn join(&self, more: &Self) -> Self {
        Self([&*self.0, &*more.0].concat().into())
    }

    pub fn last_newline(&self, before: usize) -> Option<usize> {
        let found = first_units(&self.0, before + 1).rfind('\n')?;
        self.0.get(..found).map(units)
    }

    pub fn unix_newlines(&self) -> Self {
        Self(unix_newlines(&self.0).into())
    }

    pub fn as_file(&self) -> Self {
        let text = self.0.replace("\r\n", "\n");
        Self(if text.is_empty() || text.ends_with('\n') { text } else { text + "\n" }.into())
    }

    pub fn as_json(&self) -> Self {
        Self(serde_json::Value::from(&*self.0).to_string().into())
    }

    pub fn read(&self) -> String {
        READ.set(READ.get() + 1);
        String::from(&*self.0)
    }

    pub fn read_in_pieces(&self, mut take: impl FnMut(&[u8]) -> ControlFlow<()>) {
        let mut rest = &*self.0;
        while !rest.is_empty() {
            let piece = first_units(rest, PIECE_UNITS);
            if take(piece.as_bytes()).is_break() {
                return;
            }
            rest = rest.strip_prefix(piece).unwrap_or_default();
        }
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
