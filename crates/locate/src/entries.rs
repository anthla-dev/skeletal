use std::ops::Range;

use crate::cursor::Cursor;
use crate::rows::{File, Rows, Spot};

const VERSION: u16 = 4;
const ADDRESS_BYTES: u8 = 4;
const A_START_FOLLOWS: u32 = u32::MAX;

mod attribute {
    pub(super) const LINES: u64 = 0x10;
    pub(super) const LOW: u64 = 0x11;
    pub(super) const HIGH: u64 = 0x12;
    pub(super) const RANGES: u64 = 0x55;
    pub(super) const CALL_FILE: u64 = 0x58;
    pub(super) const CALL_LINE: u64 = 0x59;
}

mod form {
    pub(super) const ADDRESS: u64 = 0x01;
    pub(super) const BLOCK_2: u64 = 0x03;
    pub(super) const BLOCK_4: u64 = 0x04;
    pub(super) const DATA_2: u64 = 0x05;
    pub(super) const DATA_4: u64 = 0x06;
    pub(super) const DATA_8: u64 = 0x07;
    pub(super) const STRING: u64 = 0x08;
    pub(super) const BLOCK: u64 = 0x09;
    pub(super) const BLOCK_1: u64 = 0x0A;
    pub(super) const DATA_1: u64 = 0x0B;
    pub(super) const FLAG: u64 = 0x0C;
    pub(super) const SIGNED: u64 = 0x0D;
    pub(super) const STRING_OFFSET: u64 = 0x0E;
    pub(super) const UNSIGNED: u64 = 0x0F;
    pub(super) const ENTRY: u64 = 0x10;
    pub(super) const ENTRY_1: u64 = 0x11;
    pub(super) const ENTRY_2: u64 = 0x12;
    pub(super) const ENTRY_4: u64 = 0x13;
    pub(super) const ENTRY_8: u64 = 0x14;
    pub(super) const ENTRY_UNSIGNED: u64 = 0x15;
    pub(super) const SECTION_OFFSET: u64 = 0x17;
    pub(super) const EXPRESSION: u64 = 0x18;
    pub(super) const FLAG_PRESENT: u64 = 0x19;
    pub(super) const SIGNATURE: u64 = 0x20;
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Sections<'a> {
    pub(crate) entries: &'a [u8],
    pub(crate) abbreviations: &'a [u8],
    pub(crate) lines: &'a [u8],
    pub(crate) ranges: &'a [u8],
}

#[derive(Debug)]
struct Abbreviation {
    code: u64,
    has_children: bool,
    attributes: Vec<(u64, u64)>,
}

#[derive(Debug, Default)]
struct Entry {
    lines: Option<u32>,
    low: Option<u32>,
    high: Option<u32>,
    ranges: Option<u32>,
    call_file: Option<u32>,
    call_line: Option<u32>,
}

enum Next<'a> {
    Entry(&'a Abbreviation, Entry),
    EndOfChildren,
}

#[derive(Debug)]
struct Inlined {
    ranges: Vec<Range<u32>>,
    call: Spot,
}

#[derive(Debug)]
pub(crate) struct Unit<'a> {
    rows: Rows<'a>,
    inlined: Vec<Inlined>,
}

pub(crate) fn read_units(sections: Sections) -> Option<Vec<Unit>> {
    let mut units = Vec::new();
    let mut at = 0;
    while at < sections.entries.len() {
        let mut cursor = Cursor::new(sections.entries, at);
        let length = cursor.word()? as usize;
        at = cursor.position().checked_add(length)?;
        units.push(Unit::read(sections, cursor.until(at)?)?);
    }
    Some(units)
}

fn read_abbreviations(section: &[u8], at: u32) -> Option<Vec<Abbreviation>> {
    let mut cursor = Cursor::new(section, at as usize);
    let mut abbreviations = Vec::new();
    loop {
        let code = cursor.unsigned()?;
        if code == 0 {
            return Some(abbreviations);
        }
        cursor.unsigned()?;
        let has_children = cursor.byte()? != 0;
        let mut attributes = Vec::new();
        loop {
            match (cursor.unsigned()?, cursor.unsigned()?) {
                (0, 0) => break,
                attribute => attributes.push(attribute),
            }
        }
        abbreviations.push(Abbreviation { code, has_children, attributes });
    }
}

fn read_value(form: u64, cursor: &mut Cursor) -> Option<u64> {
    let skip = |cursor: &mut Cursor, length: u64| cursor.skip(length).map(|()| 0);
    match form {
        form::DATA_1 | form::FLAG | form::ENTRY_1 => cursor.number(1),
        form::DATA_2 | form::ENTRY_2 => cursor.number(2),
        form::ADDRESS | form::DATA_4 | form::STRING_OFFSET | form::ENTRY | form::ENTRY_4 | form::SECTION_OFFSET => {
            cursor.number(4)
        }
        form::DATA_8 | form::ENTRY_8 | form::SIGNATURE => cursor.number(8),
        form::UNSIGNED | form::ENTRY_UNSIGNED => cursor.unsigned(),
        form::SIGNED => cursor.signed().map(i64::cast_unsigned),
        form::STRING => cursor.text().map(|_| 0),
        form::BLOCK_1 => cursor.number(1).and_then(|length| skip(cursor, length)),
        form::BLOCK_2 => cursor.number(2).and_then(|length| skip(cursor, length)),
        form::BLOCK_4 => cursor.number(4).and_then(|length| skip(cursor, length)),
        form::BLOCK | form::EXPRESSION => cursor.unsigned().and_then(|length| skip(cursor, length)),
        form::FLAG_PRESENT => Some(1),
        _ => None,
    }
}

fn read_entry<'a>(abbreviations: &'a [Abbreviation], cursor: &mut Cursor) -> Option<Next<'a>> {
    let code = cursor.unsigned()?;
    if code == 0 {
        return Some(Next::EndOfChildren);
    }
    let abbreviation = abbreviations.iter().find(|known| known.code == code)?;
    let mut entry = Entry::default();
    let mut high = None;
    for &(attribute, form) in &abbreviation.attributes {
        let value = u32::try_from(read_value(form, cursor)?).ok();
        match attribute {
            attribute::LINES => entry.lines = value,
            attribute::LOW => entry.low = value,
            attribute::HIGH => high = Some((form, value?)),
            attribute::RANGES => entry.ranges = value,
            attribute::CALL_FILE => entry.call_file = value,
            attribute::CALL_LINE => entry.call_line = value,
            _ => {}
        }
    }
    entry.high = high.and_then(|(form, high)| match form {
        form::ADDRESS => Some(high),
        _ => entry.low?.checked_add(high),
    });
    Some(Next::Entry(abbreviation, entry))
}

fn read_ranges(section: &[u8], entry: &Entry, mut start: u32) -> Option<Vec<Range<u32>>> {
    let Some(at) = entry.ranges else {
        return Some(entry.low.zip(entry.high).map(|(low, high)| low..high).into_iter().collect());
    };
    let mut cursor = Cursor::new(section, at as usize);
    let mut ranges = Vec::new();
    loop {
        match (cursor.word()?, cursor.word()?) {
            (0, 0) => return Some(ranges),
            (A_START_FOLLOWS, new_start) => start = new_start,
            (low, high) => ranges.push(start.wrapping_add(low)..start.wrapping_add(high)),
        }
    }
}

impl<'a> Unit<'a> {
    fn read(sections: Sections<'a>, mut cursor: Cursor<'a>) -> Option<Self> {
        if cursor.half()? != VERSION {
            return None;
        }
        let abbreviations = read_abbreviations(sections.abbreviations, cursor.word()?)?;
        if cursor.byte()? != ADDRESS_BYTES {
            return None;
        }
        let mut rows = None;
        let mut start = None;
        let mut inlined = Vec::new();
        let mut depth = 0_u32;
        while !cursor.is_done() {
            match read_entry(&abbreviations, &mut cursor)? {
                Next::Entry(abbreviation, entry) => {
                    let start = *start.get_or_insert(entry.low.unwrap_or(0));
                    if let Some(at) = entry.lines {
                        rows = Some(Rows::read(sections.lines, at as usize)?);
                    }
                    if let Some((file, line)) = entry.call_file.zip(entry.call_line) {
                        let ranges = read_ranges(sections.ranges, &entry, start)?;
                        inlined.push(Inlined { ranges, call: Spot { file, line } });
                    }
                    depth += u32::from(abbreviation.has_children);
                }
                Next::EndOfChildren => depth = depth.checked_sub(1)?,
            }
            if depth == 0 {
                break;
            }
        }
        Some(Self { rows: rows?, inlined })
    }

    pub(crate) fn lines_at(&self, address: u32) -> impl Iterator<Item = (File<'a>, u32)> {
        let calls =
            self.inlined.iter().rev().filter(move |call| call.ranges.iter().any(|range| range.contains(&address)));
        let spots = self.rows.at(address).into_iter().chain(calls.map(|inlined| inlined.call));
        spots.filter(|spot| spot.line > 0).filter_map(|spot| Some((self.rows.file(spot.file)?, spot.line)))
    }
}
