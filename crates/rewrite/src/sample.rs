use std::mem;

use crate::code::{
    BLOCK, BRANCH, CALL, CALL_INDIRECT, Code, ELSE, END, Emit, F64_CONST, I32, I32_CONST, I64_CONST, IF, LOCAL_GET,
    LOCAL_TEE, LOOP, NOP, RETURN, RETURN_CALL, RETURN_CALL_INDIRECT, THROW, THROW_REF, TRY_TABLE, UNREACHABLE, export,
    global,
};
use crate::index::{Global, Index, Rewritten, Type};
use crate::instructions::{Instruction, Instructions, Memory};
use crate::module::{Body, FUNCTION_TYPE, Functions, Id, Module};
use crate::origin::Followed;
use crate::patch::Patch;
use crate::protect::GLOBAL_EXPORT;
use crate::reader::{Malformed, Read};

pub const SAMPLER: &str = "__skeletal_sampler";
pub const FUEL: &str = "__skeletal_fuel";

const TABLE_EXPORT: u8 = 1;
const OF_FUNCTIONS: u8 = 0x70;
const CALLING: u32 = 4;
const CALLING_THE_SYSTEM: u32 = 1000;
const DIVIDING: u32 = 25;
const DIVIDING_BY_A_CONSTANT: u32 = 10;
const DIVIDING_FLOATS: u32 = 16;
const WORKING_ON_FLOATS: u32 = 3;
const BYTES_IN_A_STEP: u32 = 16;

struct Costs {
    imported: u32,
    before: u8,
}

impl Costs {
    fn new(imported: u32) -> Self {
        Self { imported, before: NOP }
    }

    fn of(&mut self, instruction: &Instruction, op: u8) -> u32 {
        let before = mem::replace(&mut self.before, op);
        match op {
            NOP | BLOCK | LOOP | TRY_TABLE | ELSE | END | LOCAL_GET..=LOCAL_TEE | I32_CONST..=F64_CONST => 0,
            0x6D..=0x70 | 0x7F..=0x82 if matches!(before, I32_CONST | I64_CONST) => DIVIDING_BY_A_CONSTANT,
            0x6D..=0x70 | 0x7F..=0x82 => DIVIDING,
            0x91 | 0x95 | 0x9F | 0xA3 => DIVIDING_FLOATS,
            0x8B..=0xA6 => WORKING_ON_FLOATS,
            CALL | RETURN_CALL if self.leaves(instruction) => CALLING_THE_SYSTEM,
            CALL | CALL_INDIRECT | RETURN_CALL | RETURN_CALL_INDIRECT => CALLING,
            _ => 1,
        }
    }

    fn leaves(&self, instruction: &Instruction) -> bool {
        matches!(instruction, Instruction::Call(function) if function.number() < self.imported)
    }
}

fn ends_a_block(op: u8) -> bool {
    matches!(
        op,
        UNREACHABLE | LOOP | IF | ELSE | THROW | THROW_REF | END | BRANCH..=RETURN | RETURN_CALL | RETURN_CALL_INDIRECT
    )
}

fn works_through_memory(instruction: &Instruction) -> bool {
    matches!(instruction, Instruction::Memory(Memory::Copy | Memory::Fill))
}

struct Meter {
    imported_functions: u32,
    fuel: Index<Global, Rewritten>,
    sampler: u32,
    of: Index<Type, Rewritten>,
}

impl Meter {
    fn look(&self, code: Code) -> Code {
        code.get(self.fuel).constant(0).when_less().constant(0).call_through(self.sampler, self.of).end()
    }

    fn spend(&self, code: Code, cost: u32) -> Code {
        self.look(code.get(self.fuel).constant(cost.cast_signed()).subtract().set(self.fuel))
    }

    fn spend_by_size(&self, code: Code, size: u32) -> Code {
        let cost = code.tee_local(size).get(self.fuel).get_local(size).constant(BYTES_IN_A_STEP.ilog2().cast_signed());
        self.look(cost.shift_right().subtract().set(self.fuel))
    }

    fn body<'a>(&self, body: &Body<'a>, spare: u32) -> Read<Patch<'a>> {
        let mut patch = Patch::new(body.bytes);
        let mut instructions = Instructions::new(body.instructions()?);
        let (mut start, mut total) = (instructions.position(), 0);
        let mut costs = Costs::new(self.imported_functions);
        let mut spares: &[u8] = &[];
        while let Some(instruction) = instructions.next()? {
            let op = instructions.op();
            let has_a_size = works_through_memory(&instruction);
            if !has_a_size {
                total += costs.of(&instruction, op);
            }
            if has_a_size || ends_a_block(op) {
                if total > 0 {
                    patch.insert(start, |code| self.spend(code, total));
                }
                (start, total) = (instructions.position(), 0);
            }
            if has_a_size {
                patch.insert(instructions.start(), |code| self.spend_by_size(code, spare));
                spares = &[I32];
            }
        }
        body.declare(spares, &mut patch)?;
        Ok(patch)
    }
}

pub fn sample(module: &[u8]) -> Result<Vec<u8>, Malformed> {
    sample_and_follow(module, &mut Followed::default())
}

pub(crate) fn sample_and_follow(module: &[u8], followed: &mut Followed) -> Read<Vec<u8>> {
    let module = Module::read(module)?.without_custom_sections();
    let imported = module.imported()?;
    let functions = Functions::read(&module)?;
    let (types, mut new_types) = module.longer(Id::Type, 1)?;
    let (tables, mut new_tables) = module.longer(Id::Table, 1)?;
    let (globals, mut new_globals) = module.longer(Id::Global, 1)?;
    let (_, mut new_exports) = module.longer(Id::Export, 2)?;
    let meter = Meter {
        imported_functions: imported.functions,
        fuel: Index::new(imported.globals + globals),
        sampler: imported.tables + tables,
        of: Index::new(types),
    };
    new_types.extend_from_slice(&[FUNCTION_TYPE, 0, 0]);
    new_tables.extend_from_slice(&[OF_FUNCTIONS, 0, 1]);
    global(&mut new_globals, true, i32::MAX);
    export(&mut new_exports, SAMPLER, TABLE_EXPORT, meter.sampler);
    export(&mut new_exports, FUEL, GLOBAL_EXPORT, meter.fuel.number());

    let mut code = module.section(Id::Code)?;
    let mut new_code = Vec::with_capacity(code.rest().len() * 2);
    let bodies = code.unsigned()?;
    new_code.unsigned(bodies);
    for defined in 0..bodies as usize {
        let body = Body::read(&mut code)?;
        let patch = meter.body(&body, functions.locals_of(defined, &body)?)?;
        patch.write_sized(&mut new_code);
        followed.body(&patch, body.start, &new_code);
    }
    Ok(module.with(&[
        (Id::Type, new_types),
        (Id::Table, new_tables),
        (Id::Global, new_globals),
        (Id::Export, new_exports),
        (Id::Code, new_code),
    ]))
}

pub fn block_from(module: &[u8], start: u32) -> Result<Vec<(u32, u32)>, Malformed> {
    let module = Module::read(module)?;
    let mut costs = Costs::new(module.imported()?.functions);
    let mut code = module.section(Id::Code)?;
    for _ in 0..code.unsigned()? {
        let body = Body::read(&mut code)?;
        let Some(within) = (start as usize).checked_sub(body.start).filter(|&at| at < body.bytes.len()) else {
            continue;
        };
        let mut instructions = Instructions::new(body.reader_at(within)?);
        let mut block = Vec::new();
        while let Some(instruction) = instructions.next()? {
            let has_a_size = works_through_memory(&instruction);
            if has_a_size && !block.is_empty() {
                break;
            }
            let at = u32::try_from(body.start + instructions.start()).map_err(|_| Malformed::NumberTooLarge)?;
            block.push((at, costs.of(&instruction, instructions.op())));
            if has_a_size || ends_a_block(instructions.op()) {
                break;
            }
        }
        return Ok(block);
    }
    Ok(Vec::new())
}
