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
pub struct Text {
    units: usize,
    letters: Rc<str>,
}

impl From<&str> for Text {
    fn from(text: &str) -> Self {
        Self { units: units(text), letters: text.into() }
    }
}

impl Default for Text {
    fn default() -> Self {
        Self::from("")
    }
}

impl Text {
    fn is_ascii(&self) -> bool {
        self.units == self.letters.len()
    }

    fn start(&self, most: usize) -> &str {
        if self.is_ascii() {
            self.letters.get(..most).unwrap_or(&self.letters)
        } else {
            first_units(&self.letters, most)
        }
    }

    pub fn units(&self) -> usize {
        self.units
    }

    pub fn is_empty(&self) -> bool {
        self.units == 0
    }

    pub fn is_blank(&self) -> bool {
        self.letters.trim().is_empty()
    }

    pub fn first_units(&self, most: usize) -> Self {
        if self.units <= most { self.clone() } else { self.start(most).into() }
    }

    pub fn after_units(&self, count: usize) -> Self {
        self.letters.strip_prefix(self.start(count)).unwrap_or_default().into()
    }

    pub fn join(&self, more: &Self) -> Self {
        Self { units: self.units + more.units, letters: [&*self.letters, &*more.letters].concat().into() }
    }

    pub fn last_newline(&self, before: usize) -> Option<usize> {
        let line = self.start(before + 1).rsplit_once('\n')?.0;
        Some(if self.is_ascii() { line.len() } else { units(line) })
    }

    pub fn unix_newlines(&self) -> Self {
        (&*unix_newlines(&self.letters)).into()
    }

    pub fn as_file(&self) -> Self {
        let text = self.letters.replace("\r\n", "\n");
        let end = if text.is_empty() || text.ends_with('\n') { "" } else { "\n" };
        (&*(text + end)).into()
    }

    pub fn as_json(&self) -> Self {
        (&*serde_json::Value::from(&*self.letters).to_string()).into()
    }

    pub fn read(&self) -> String {
        READ.set(READ.get() + 1);
        String::from(&*self.letters)
    }

    pub fn read_in_pieces(&self, mut take: impl FnMut(&[u8]) -> ControlFlow<()>) {
        let mut rest = &*self.letters;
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

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

        #[test]
        fn a_text_is_cut_and_joined_where_a_browser_would(text in "[ab\n é😀]{0,12}", at in 0..16_usize) {
            let whole = Text::from(&*text);
            let (start, rest) = (whole.first_units(at), whole.after_units(at));
            prop_assert_eq!(whole.units(), text.encode_utf16().count());
            prop_assert_eq!(&start, &first_units(&text, at).into());
            prop_assert_eq!(start.join(&rest), whole.clone());
            let units: Vec<_> = text.encode_utf16().take(at + 1).collect();
            prop_assert_eq!(whole.last_newline(at), units.iter().rposition(|&unit| unit == u16::from(b'\n')));
        }
    }
}
