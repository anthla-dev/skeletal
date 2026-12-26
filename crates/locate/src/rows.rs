use crate::cursor::Cursor;

const VERSION: u16 = 4;
const ADDRESS_BYTES: usize = 4;
const LAST_OF_32_BITS: u32 = 0xFFFF_FFF0;

mod standard {
    pub(super) const COPY: u8 = 1;
    pub(super) const ADVANCE_ADDRESS: u8 = 2;
    pub(super) const ADVANCE_LINE: u8 = 3;
    pub(super) const SET_FILE: u8 = 4;
    pub(super) const ADD_CONSTANT_ADDRESS: u8 = 8;
    pub(super) const ADVANCE_ADDRESS_FIXED: u8 = 9;
}

mod extended {
    pub(super) const END: u8 = 1;
    pub(super) const SET_ADDRESS: u8 = 2;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct File<'a> {
    pub(crate) folder: Option<&'a str>,
    pub(crate) name: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Spot {
    pub(crate) file: u32,
    pub(crate) line: u32,
}

#[derive(Debug, Clone, Copy)]
struct Row {
    address: u32,
    spot: Option<Spot>,
}

#[derive(Debug)]
pub(crate) struct Rows<'a> {
    files: Vec<File<'a>>,
    sequences: Vec<Vec<Row>>,
}

struct Program {
    step: u32,
    line_base: i8,
    line_range: u8,
    operands: Vec<u8>,
}

struct Machine {
    address: u32,
    spot: Spot,
    known: Option<Spot>,
    sequence: Vec<Row>,
}

impl Machine {
    const START: Self = Self { address: 0, spot: Spot { file: 1, line: 1 }, known: None, sequence: Vec::new() };

    fn advance(&mut self, by: u32) {
        self.address = self.address.wrapping_add(by);
    }

    fn move_line(&mut self, by: i64) -> Option<()> {
        self.spot.line = u32::try_from(i64::from(self.spot.line).checked_add(by)?).ok()?;
        Some(())
    }

    fn note(&mut self) {
        if self.spot.line > 0 {
            self.known = Some(self.spot);
        }
        self.sequence.push(Row { address: self.address, spot: self.known });
    }
}

impl<'a> Rows<'a> {
    pub(crate) fn read(section: &'a [u8], at: usize) -> Option<Self> {
        let mut cursor = Cursor::new(section, at);
        let length = cursor.word().filter(|&length| length < LAST_OF_32_BITS)?;
        let mut cursor = cursor.until(cursor.position().checked_add(length as usize)?)?;
        if cursor.half()? != VERSION {
            return None;
        }
        let header = cursor.word()?;
        let code = cursor.position().checked_add(header as usize)?;
        let step = u32::from(cursor.byte()?);
        cursor.skip(2)?;
        let line_base = cursor.byte()?.cast_signed();
        let line_range = Some(cursor.byte()?).filter(|&range| range > 0)?;
        let operands = usize::from(cursor.byte()?).checked_sub(1)?;
        let program = Program { step, line_base, line_range, operands: cursor.take(operands)?.to_vec() };
        let files = read_files(&mut cursor)?;
        cursor.take(code.checked_sub(cursor.position())?)?;
        Some(Self { files, sequences: program.run(cursor)? })
    }

    pub(crate) fn file(&self, number: u32) -> Option<File<'a>> {
        self.files.get((number as usize).checked_sub(1)?).copied()
    }

    pub(crate) fn at(&self, address: u32) -> Option<Spot> {
        self.sequences.iter().find_map(|sequence| {
            let after = sequence.partition_point(|row| row.address <= address);
            sequence.get(after.checked_sub(1)?)?.spot
        })
    }
}

fn read_files<'a>(cursor: &mut Cursor<'a>) -> Option<Vec<File<'a>>> {
    let mut folders = Vec::new();
    loop {
        match cursor.text()? {
            "" => break,
            folder => folders.push(folder),
        }
    }
    let mut files = Vec::new();
    loop {
        let name = cursor.text()?;
        if name.is_empty() {
            return Some(files);
        }
        let folder = usize::try_from(cursor.unsigned()?).ok()?;
        cursor.unsigned()?;
        cursor.unsigned()?;
        files.push(File { folder: folder.checked_sub(1).and_then(|at| folders.get(at)).copied(), name });
    }
}

impl Program {
    fn special(&self, opcode: u8) -> (u32, i64) {
        let adjusted = opcode.saturating_sub(self.first_special());
        let addresses = u32::from(adjusted / self.line_range) * self.step;
        (addresses, i64::from(self.line_base) + i64::from(adjusted % self.line_range))
    }

    fn first_special(&self) -> u8 {
        u8::try_from(self.operands.len() + 1).unwrap_or(u8::MAX)
    }

    fn run(&self, mut code: Cursor) -> Option<Vec<Vec<Row>>> {
        let mut sequences = Vec::new();
        let mut machine = Machine::START;
        while !code.is_done() {
            let opcode = code.byte()?;
            if opcode >= self.first_special() {
                let (addresses, lines) = self.special(opcode);
                machine.advance(addresses);
                machine.move_line(lines)?;
                machine.note();
                continue;
            }
            match opcode {
                0 => {
                    let length = usize::try_from(code.unsigned()?).ok()?;
                    let mut inside = Cursor::new(code.take(length)?, 0);
                    match inside.byte()? {
                        extended::END => {
                            machine.sequence.push(Row { address: machine.address, spot: None });
                            sequences.push(std::mem::replace(&mut machine, Machine::START).sequence);
                        }
                        extended::SET_ADDRESS => {
                            machine.address = inside.number(ADDRESS_BYTES)?.try_into().ok()?;
                        }
                        _ => {}
                    }
                }
                standard::COPY => machine.note(),
                standard::ADVANCE_ADDRESS => {
                    let steps = u32::try_from(code.unsigned()?).ok()?;
                    machine.advance(steps.wrapping_mul(self.step));
                }
                standard::ADVANCE_LINE => machine.move_line(code.signed()?)?,
                standard::SET_FILE => machine.spot.file = code.unsigned()?.try_into().ok()?,
                standard::ADD_CONSTANT_ADDRESS => machine.advance(self.special(u8::MAX).0),
                standard::ADVANCE_ADDRESS_FIXED => machine.advance(code.half()?.into()),
                _ => {
                    let operands = self.operands.get(usize::from(opcode) - 1).copied()?;
                    for _ in 0..operands {
                        code.unsigned()?;
                    }
                }
            }
        }
        Some(sequences)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line_table(code: &[u8]) -> Vec<u8> {
        let lengths = [0, 1, 1, 1, 1, 0, 0, 0, 1, 0, 0, 1];
        let header = [&[2, 1, 1, 0xFB, 14, 13], &lengths[..], b"\0main.cpp\0\0\0\0\0"].concat();
        let size = |bytes: usize| u32::try_from(bytes).unwrap().to_le_bytes();
        let rest = [&4_u16.to_le_bytes()[..], &size(header.len()), &header, code].concat();
        [&size(rest.len())[..], &rest].concat()
    }

    fn lines(code: &[u8]) -> Option<Vec<Option<u32>>> {
        let table = line_table(code);
        let rows = Rows::read(&table, 0)?;
        Some((0..12).map(|address| rows.at(address).map(|spot| spot.line)).collect())
    }

    #[test]
    fn instructions_that_compilers_rarely_write_are_understood_too() {
        let set_address = [0, 5, 2, 3, 0, 0, 0];
        let end = [0, 1, 1];
        let unknown = [0, 3, 0x80, 9, 9];
        let code =
            [&set_address[..], &[3, 6, 7, 1], &[9, 4, 0], &unknown, &[12, 5, 10, 11, 6, 34], &[2, 1], &end].concat();
        let seven = Some(7);
        let expected = [None, None, None, seven, seven, seven, seven, seven, seven, Some(9), Some(9), None];
        assert_eq!(lines(&code), Some(expected.to_vec()));
    }

    #[test]
    fn what_ends_in_the_middle_of_an_instruction_or_has_another_version_is_refused() {
        assert_eq!(lines(&[2]), None);
        assert_eq!(lines(&[0, 5, 2, 3]), None);
        let mut newer = line_table(&[]);
        newer[4] = 5;
        assert!(Rows::read(&newer, 0).is_none());
    }
}
