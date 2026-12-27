use crate::code::{Code, END, Emit, I32, I32_CONST, export};
use crate::index::{Global, Index, Original, Rewritten};
use crate::instructions::{Instruction, Instructions};
use crate::module::{Body, Id, Module};
use crate::origin::Followed;
use crate::patch::Patch;
use crate::reader::{Malformed, Read, Reader};

pub const OVERFLOW_FLAG: &str = "__skeletal_stack_overflow";

const LOWEST_ADDRESS: &[u8] = b"__stack_low";
const GLOBAL_EXPORT: u8 = 3;
const MUTABLE: u8 = 1;

pub fn check_stack(module: &[u8]) -> Result<Vec<u8>, Malformed> {
    check_stack_and_follow(module, &mut Followed::default())
}

pub(crate) fn check_stack_and_follow(module: &[u8], followed: &mut Followed) -> Read<Vec<u8>> {
    let module = Module::read(module)?.without_custom_sections();
    let imported = module.imported()?.globals;
    let mut globals = module.section(Id::Global)?;
    let mut exports = module.section(Id::Export)?;
    let mut code = module.section(Id::Code)?;

    let floor = exported_global(exports.clone(), LOWEST_ADDRESS)?
        .and_then(|index| index.defined_after(imported))
        .map_or(Ok(None), |at| constant_global(globals.clone(), at))?
        .unwrap_or(0);

    let global_count = globals.unsigned()?;
    if !globals.rest().starts_with(&[I32, MUTABLE]) {
        return Err(Malformed::Unsupported("first global"));
    }
    let pointer: Index<Global, Original> = Index::new(imported);
    let flag: Index<Global, Rewritten> = Index::new(imported + global_count);
    let set_and_check = Code::default()
        .set(pointer.unmoved())
        .get(pointer.unmoved())
        .constant(floor)
        .when_less()
        .constant(1)
        .set(flag)
        .unreachable()
        .end()
        .bytes();

    let mut new_globals = Vec::with_capacity(globals.rest().len() + 16);
    new_globals.unsigned(global_count + 1);
    new_globals.extend_from_slice(globals.rest());
    new_globals.extend_from_slice(&[I32, MUTABLE]);
    new_globals.extend(Code::default().constant(0).end().bytes());

    let mut new_exports = Vec::with_capacity(exports.rest().len() + 40);
    new_exports.unsigned(exports.unsigned()? + 1);
    new_exports.extend_from_slice(exports.rest());
    export(&mut new_exports, OVERFLOW_FLAG, GLOBAL_EXPORT, flag.number());

    let mut new_code = Vec::with_capacity(code.rest().len() * 11 / 10);
    let bodies = code.unsigned()?;
    new_code.unsigned(bodies);
    let mut checks = 0;
    for _ in 0..bodies {
        let body = Body::read(&mut code)?;
        let mut patch = Patch::new(body.bytes);
        let mut instructions = Instructions::new(body.instructions()?);
        while let Some(instruction) = instructions.next()? {
            if instruction == Instruction::SetGlobal(pointer) {
                patch.replace(instructions.start()..instructions.position(), &set_and_check);
                checks += 1;
            }
        }
        patch.write_sized(&mut new_code);
        followed.body(&patch, body.start, &new_code);
    }
    if checks == 0 {
        return Err(Malformed::Unsupported("module that never moves its stack pointer"));
    }
    Ok(module.with(&[(Id::Global, new_globals), (Id::Export, new_exports), (Id::Code, new_code)]))
}

fn exported_global(mut exports: Reader, wanted: &[u8]) -> Read<Option<Index<Global, Original>>> {
    for _ in 0..exports.unsigned()? {
        let name = exports.sized()?;
        let kind = exports.byte()?;
        let index = Index::read(&mut exports)?;
        if kind == GLOBAL_EXPORT && name == wanted {
            return Ok(Some(index));
        }
    }
    Ok(None)
}

fn constant_global(mut globals: Reader, wanted: usize) -> Read<Option<i32>> {
    for at in 0..globals.unsigned()? as usize {
        globals.take(2)?;
        if globals.byte()? != I32_CONST {
            return Ok(None);
        }
        let value = globals.signed()?;
        if globals.byte()? != END {
            return Ok(None);
        }
        if at == wanted {
            return Ok(Some(value));
        }
    }
    Ok(None)
}
