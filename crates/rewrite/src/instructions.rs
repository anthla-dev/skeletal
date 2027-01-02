use crate::code::{
    BLOCK, BULK, CALL, CALL_INDIRECT, END, F32, F64, GLOBAL_SET, I32, I32_ADD, I32_CONST, I64, IF, LOOP, MEMORY_COPY,
    MEMORY_FILL, MEMORY_GROW, MEMORY_SIZE, NOP, REF_FUNC, RETURN_CALL, RETURN_CALL_INDIRECT, TABLE_INIT, TRY_TABLE,
};
use crate::index::{Function, Global, Index, Original, Type};
use crate::reader::{Malformed, Read, Reader};

#[derive(Debug, Clone, Copy)]
enum Operands {
    None,
    Numbers(u8),
    Bytes(u8),
    Memory,
    Labels,
    Types,
    TryTable,
    Bulk,
    Vector,
    Atomic,
    Unknown,
}

const OPERANDS: [Operands; 256] = operands();

#[expect(clippy::indexing_slicing, reason = "evaluated by the compiler, which refuses a wrong index")]
const fn operands() -> [Operands; 256] {
    let mut table = [Operands::Unknown; 256];
    let mut op = 0;
    while op < 256 {
        table[op] = match op {
            0x00 | 0x01 | 0x05 | 0x0A | 0x0B | 0x0F | 0x1A | 0x1B | 0x45..=0xC4 | 0xD1 => Operands::None,
            0x02..=0x04 | 0x08 | 0x0C | 0x0D | 0x10 | 0x12 | 0x20..=0x26 | 0x3F..=0x42 | 0xD0 | 0xD2 => {
                Operands::Numbers(1)
            }
            0x11 | 0x13 => Operands::Numbers(2),
            0x0E => Operands::Labels,
            0x1C => Operands::Types,
            0x1F => Operands::TryTable,
            0x28..=0x3E => Operands::Memory,
            0x43 => Operands::Bytes(4),
            0x44 => Operands::Bytes(8),
            0xFC => Operands::Bulk,
            0xFD => Operands::Vector,
            0xFE => Operands::Atomic,
            _ => Operands::Unknown,
        };
        op += 1;
    }
    table
}

const VECTOR: u8 = 0xFD;
const ATOMIC: u8 = 0xFE;
const MEMORY_INIT: u32 = 8;
const DATA_DROP: u32 = 9;
const ELEMENTS_DROP: u32 = 13;

const CATCH_ALL: u8 = 0x02;
const MEMORY_IS_NAMED: u32 = 0x40;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Instruction {
    Block,
    Loop,
    TryTable(Vec<u32>),
    End,
    Call(Index<Function, Original>),
    CallIndirect(Index<Type, Original>),
    Reference(Index<Function, Original>),
    SetGlobal(Index<Global, Original>),
    Constant(i32),
    Add,
    Memory(Memory),
    UnusualMemory,
    Segment,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Memory {
    Load(Argument),
    Store(u8, Argument),
    Size,
    Grow,
    Copy,
    Fill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Argument {
    pub(crate) op: u8,
    pub(crate) align: u32,
    pub(crate) offset: u32,
}

#[derive(Debug, Clone)]
pub(crate) struct Instructions<'a> {
    reader: Reader<'a>,
    op: u8,
    operands: usize,
}

impl<'a> Instructions<'a> {
    pub(crate) fn new(reader: Reader<'a>) -> Self {
        Self { op: NOP, operands: reader.position(), reader }
    }

    pub(crate) fn into_reader(self) -> Reader<'a> {
        self.reader
    }

    pub(crate) fn op(&self) -> u8 {
        self.op
    }

    pub(crate) fn start(&self) -> usize {
        self.operands.saturating_sub(1)
    }

    pub(crate) fn operands(&self) -> usize {
        self.operands
    }

    pub(crate) fn position(&self) -> usize {
        self.reader.position()
    }

    pub(crate) fn next(&mut self) -> Read<Option<Instruction>> {
        if self.reader.is_done() {
            return Ok(None);
        }
        let op = self.reader.byte()?;
        self.op = op;
        self.operands = self.reader.position();
        let mut ahead = self.reader.clone();
        let mut catches = Vec::new();
        self.skip_operands(op, &mut catches)?;
        Ok(Some(match op {
            BLOCK | IF => Instruction::Block,
            LOOP => Instruction::Loop,
            TRY_TABLE => Instruction::TryTable(catches),
            END => Instruction::End,
            CALL | RETURN_CALL => Instruction::Call(Index::read(&mut ahead)?),
            CALL_INDIRECT | RETURN_CALL_INDIRECT => Instruction::CallIndirect(Index::read(&mut ahead)?),
            REF_FUNC => Instruction::Reference(Index::read(&mut ahead)?),
            GLOBAL_SET => Instruction::SetGlobal(Index::read(&mut ahead)?),
            I32_CONST => Instruction::Constant(ahead.signed()?),
            I32_ADD => Instruction::Add,
            0x28..=0x3E => read_access(op, &mut ahead)?,
            MEMORY_SIZE => Instruction::Memory(Memory::Size),
            MEMORY_GROW => Instruction::Memory(Memory::Grow),
            BULK => match ahead.unsigned()? {
                MEMORY_COPY => Instruction::Memory(Memory::Copy),
                MEMORY_FILL => Instruction::Memory(Memory::Fill),
                MEMORY_INIT => Instruction::UnusualMemory,
                DATA_DROP | TABLE_INIT | ELEMENTS_DROP => Instruction::Segment,
                _ => Instruction::Other,
            },
            VECTOR => match ahead.unsigned()? {
                0..=11 | 84..=93 => Instruction::UnusualMemory,
                _ => Instruction::Other,
            },
            ATOMIC => Instruction::UnusualMemory,
            _ => Instruction::Other,
        }))
    }

    fn skip_operands(&mut self, op: u8, catches: &mut Vec<u32>) -> Read<()> {
        let reader = &mut self.reader;
        match OPERANDS.get(usize::from(op)).copied().unwrap_or(Operands::Unknown) {
            Operands::None => Ok(()),
            Operands::Numbers(count) => (0..count).try_for_each(|_| reader.skip_number()),
            Operands::Bytes(count) => reader.take(count.into()).map(drop),
            Operands::Memory => skip_memory_argument(reader),
            Operands::Labels => {
                let labels = reader.unsigned()?;
                (0..=labels).try_for_each(|_| reader.skip_number())
            }
            Operands::Types => {
                let types = reader.unsigned()?;
                (0..types).try_for_each(|_| skip_value_type(reader))
            }
            Operands::TryTable => {
                reader.skip_number()?;
                *catches = reader.list(read_catch)?;
                Ok(())
            }
            Operands::Bulk => match reader.unsigned()? {
                0..=7 => Ok(()),
                9 | 11 | 13 | 15..=17 => reader.skip_number(),
                8 | 10 | 12 | 14 => reader.skip_number().and_then(|()| reader.skip_number()),
                _ => Err(Malformed::Unsupported("instruction")),
            },
            Operands::Vector => match reader.unsigned()? {
                0..=11 | 92 | 93 => skip_memory_argument(reader),
                12 | 13 => reader.take(16).map(drop),
                21..=34 => reader.take(1).map(drop),
                84..=91 => skip_memory_argument(reader).and_then(|()| reader.take(1)).map(drop),
                _ => Ok(()),
            },
            Operands::Atomic => match reader.unsigned()? {
                3 => reader.take(1).map(drop),
                _ => skip_memory_argument(reader),
            },
            Operands::Unknown => Err(Malformed::Unsupported("instruction")),
        }
    }
}

fn read_access(op: u8, reader: &mut Reader) -> Read<Instruction> {
    let align = reader.unsigned()?;
    if align & MEMORY_IS_NAMED != 0 {
        return Ok(Instruction::UnusualMemory);
    }
    let argument = Argument { op, align, offset: reader.unsigned()? };
    Ok(Instruction::Memory(match op {
        0x36 | 0x3A | 0x3B => Memory::Store(I32, argument),
        0x37 | 0x3C..=0x3E => Memory::Store(I64, argument),
        0x38 => Memory::Store(F32, argument),
        0x39 => Memory::Store(F64, argument),
        _ => Memory::Load(argument),
    }))
}

fn read_catch(reader: &mut Reader) -> Read<u32> {
    if reader.byte()? < CATCH_ALL {
        reader.skip_number()?;
    }
    reader.unsigned()
}

fn skip_memory_argument(reader: &mut Reader) -> Read<()> {
    if reader.unsigned()? & MEMORY_IS_NAMED != 0 {
        reader.skip_number()?;
    }
    reader.skip_number()
}

pub(crate) fn skip_value_type(reader: &mut Reader) -> Read<()> {
    if matches!(reader.byte()?, 0x63 | 0x64) { reader.skip_number() } else { Ok(()) }
}
