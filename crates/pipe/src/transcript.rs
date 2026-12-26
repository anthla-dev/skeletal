use serde::{Deserialize, Serialize};

use crate::shared::{Shared, WORD_BYTES, Word};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Program,
    Interactor,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct Turn {
    pub from: Side,
    pub text: String,
    pub bytes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct Transcript {
    pub turns: Vec<Turn>,
    pub earlier: u32,
}

pub const TURNS_KEPT: u32 = 256;
pub const TURN_BYTES: u32 = 1024;

const NEXT_ORDER: Word = Word(0);
const HEADER_WORDS: u32 = 3;
const NOTE_WORDS: u32 = 2;
const NOTES_WORDS: u32 = TURNS_KEPT * NOTE_WORDS;
const TEXTS: u32 = (HEADER_WORDS + 2 * NOTES_WORDS) * WORD_BYTES;

pub const TRANSCRIPT_BYTES: u32 = TEXTS + 2 * TURNS_KEPT * TURN_BYTES;

impl Side {
    const BOTH: [Self; 2] = [Self::Program, Self::Interactor];

    const fn index(self) -> u32 {
        self as u32
    }

    const fn taken(self) -> Word {
        Word(1 + self.index())
    }

    const fn order(self, slot: u32) -> Word {
        Word(HEADER_WORDS + self.index() * NOTES_WORDS + slot * NOTE_WORDS)
    }

    const fn length(self, slot: u32) -> Word {
        Word(self.order(slot).0 + 1)
    }

    const fn text(self, slot: u32) -> u32 {
        TEXTS + (self.index() * TURNS_KEPT + slot) * TURN_BYTES
    }
}

#[derive(Debug)]
pub struct Recorder<S> {
    memory: S,
    side: Side,
    next: Option<u32>,
    slot: u32,
    bytes: u32,
}

impl<S: Shared> Recorder<S> {
    pub fn new(memory: S, side: Side) -> Self {
        Self { memory, side, next: None, slot: 0, bytes: 0 }
    }

    pub fn note(&mut self, printed: &[u8]) {
        if printed.is_empty() {
            return;
        }
        let Self { memory, side, .. } = self;
        if self.next != Some(memory.load(NEXT_ORDER)) {
            let order = memory.add(NEXT_ORDER, 1);
            self.next = Some(order.wrapping_add(1));
            self.slot = memory.load(side.taken()) % TURNS_KEPT;
            self.bytes = 0;
            memory.store(side.order(self.slot), order);
            memory.store(side.length(self.slot), 0);
            memory.add(side.taken(), 1);
        }
        let room = TURN_BYTES.saturating_sub(self.bytes) as usize;
        let kept = printed.get(..room).unwrap_or(printed);
        if !kept.is_empty() {
            memory.write(side.text(self.slot) + self.bytes, kept);
        }
        self.bytes = self.bytes.saturating_add(u32::try_from(printed.len()).unwrap_or(u32::MAX));
        memory.store(side.length(self.slot), self.bytes);
    }
}

pub fn read<S: Shared>(memory: &S) -> Transcript {
    let turn = |side: Side, slot: u32| {
        let bytes = memory.load(side.length(slot));
        let mut text = vec![0; bytes.min(TURN_BYTES) as usize];
        memory.read(side.text(slot), &mut text);
        (memory.load(side.order(slot)), Turn { from: side, text: String::from_utf8_lossy(&text).into_owned(), bytes })
    };
    let mut turns: Vec<_> = Side::BOTH
        .into_iter()
        .flat_map(|side| (0..memory.load(side.taken()).min(TURNS_KEPT)).map(move |slot| turn(side, slot)))
        .collect();
    turns.sort_by_key(|&(order, _)| order);
    let earlier = turns.first().map_or(0, |&(order, _)| order);
    Transcript { turns: turns.into_iter().map(|(_, turn)| turn).collect(), earlier }
}
