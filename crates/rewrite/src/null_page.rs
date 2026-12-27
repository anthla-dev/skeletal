use std::ops::Range;

use crate::code::{Code, END, Emit, I32, I32_CONST};
use crate::instructions::{Argument, Instruction, Memory};
use crate::module::{Body, Id, Module};
use crate::patch::Patch;
use crate::reader::{Malformed, Read};

pub(crate) const UNMAPPED_BYTES: u32 = UNMAPPED_PAGES * PAGE_BYTES;

const PAGE_BYTES: u32 = 64 * 1024;
const UNMAPPED_PAGES: u32 = 1;
const FAILED: i32 = -1;
const NO_MOST: u32 = 0;
const HAS_MOST: u32 = 1;
const ACTIVE: u32 = 0;

fn moved(address: u32) -> i32 {
    address.wrapping_sub(UNMAPPED_BYTES).cast_signed()
}

#[derive(Debug)]
struct Spares {
    first: u32,
    kinds: Vec<u8>,
}

impl Spares {
    fn take(&mut self, kind: u8, nth: usize) -> u32 {
        let known = self.kinds.iter().enumerate().filter(|&(_, known)| *known == kind).nth(nth).map(|(at, _)| at);
        let at = known.unwrap_or_else(|| {
            self.kinds.push(kind);
            self.kinds.len() - 1
        });
        self.first.saturating_add(u32::try_from(at).unwrap_or(u32::MAX))
    }
}

#[derive(Debug)]
pub(crate) struct Translation {
    spares: Spares,
    constant: (Range<usize>, i32),
    sum_ends_at: usize,
}

impl Translation {
    pub(crate) fn new(locals: u32) -> Self {
        Self { spares: Spares { first: locals, kinds: Vec::new() }, constant: (0..0, 0), sum_ends_at: 0 }
    }

    pub(crate) fn translate(&mut self, instruction: &Instruction, at: Range<usize>, patch: &mut Patch) -> Read<()> {
        match *instruction {
            Instruction::Constant(value) => self.constant = (at, value),
            Instruction::Add if self.constant.0.end == at.start => self.sum_ends_at = at.end,
            Instruction::Memory(Memory::Load(Argument { op, align, offset }))
                if self.sum_ends_at == at.start && offset < UNMAPPED_BYTES =>
            {
                let (constant, value) = &self.constant;
                patch.replace(constant.clone(), |code| code.constant(value.wrapping_add(moved(offset))));
                patch.replace(at, |code| code.memory(op, align, 0));
            }
            Instruction::Memory(memory) => patch.replace(at, |code| self.write(memory, code)),
            Instruction::UnusualMemory => return Err(Malformed::Unsupported("way to use memory")),
            _ => {}
        }
        Ok(())
    }

    fn write(&mut self, memory: Memory, code: Code) -> Code {
        match memory {
            Memory::Load(Argument { op, align, offset }) | Memory::Store(_, Argument { op, align, offset })
                if offset >= UNMAPPED_BYTES =>
            {
                code.memory(op, align, offset - UNMAPPED_BYTES)
            }
            Memory::Load(Argument { op, align, offset }) => code.constant(moved(offset)).add().memory(op, align, 0),
            Memory::Store(kind, Argument { op, align, offset }) => {
                let value = self.spares.take(kind, 0);
                code.set_local(value).constant(moved(offset)).add().get_local(value).memory(op, align, 0)
            }
            Memory::Size => code.memory_size().constant(UNMAPPED_PAGES.cast_signed()).add(),
            Memory::Grow => {
                let before = self.spares.take(I32, 0);
                code.memory_grow()
                    .tee_local(before)
                    .constant(UNMAPPED_PAGES.cast_signed())
                    .add()
                    .constant(FAILED)
                    .get_local(before)
                    .constant(FAILED)
                    .choose_if_different()
            }
            Memory::Copy | Memory::Fill => {
                let [size, second, to] = [0, 1, 2].map(|nth| self.spares.take(I32, nth));
                let code = code.set_local(size).set_local(second).set_local(to).get_local(size).when_not_zero();
                let code = code.get_local(to).constant(moved(0)).add().get_local(second);
                if memory == Memory::Copy {
                    code.constant(moved(0)).add().get_local(size).memory_copy().end()
                } else {
                    code.get_local(size).memory_fill().end()
                }
            }
        }
    }

    pub(crate) fn declare_locals<'a>(self, body: &Body<'a>, patch: &mut Patch<'a>) -> Read<()> {
        body.declare(&self.spares.kinds, patch)
    }
}

pub(crate) fn sections(module: &Module) -> Read<[(Id, Vec<u8>); 2]> {
    Ok([(Id::Memory, memory(module)?), (Id::Data, data(module)?)])
}

fn memory(module: &Module) -> Read<Vec<u8>> {
    let mut memories = module.section(Id::Memory)?;
    let (count, flags) = (memories.unsigned()?, memories.unsigned()?);
    let limits = match (count, flags) {
        (1, NO_MOST) => 1,
        (1, HAS_MOST) => 2,
        _ => return Err(Malformed::Unsupported("memory")),
    };
    let mut out = Vec::new();
    out.unsigned(count);
    out.unsigned(flags);
    for _ in 0..limits {
        let pages = memories.unsigned()?.checked_sub(UNMAPPED_PAGES);
        out.unsigned(pages.ok_or(Malformed::Unsupported("memory"))?);
    }
    Ok(out)
}

fn data(module: &Module) -> Read<Vec<u8>> {
    let (segments, mut data) = module.items(Id::Data)?;
    let mut out = Vec::with_capacity(data.rest().len() + 1);
    out.unsigned(segments);
    for _ in 0..segments {
        if data.unsigned()? != ACTIVE || data.byte()? != I32_CONST {
            return Err(Malformed::Unsupported("data segment"));
        }
        let address = data.signed()?.cast_unsigned();
        if data.byte()? != END || address < UNMAPPED_BYTES {
            return Err(Malformed::Unsupported("data segment"));
        }
        out.unsigned(ACTIVE);
        out.extend(Code::default().constant(moved(address)).end().bytes());
        out.sized(data.sized()?);
    }
    Ok(out)
}
