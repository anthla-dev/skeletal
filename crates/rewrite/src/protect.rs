use crate::code::{Code, END, Emit, I32, I32_CONST, export, length};
use crate::index::{Global, Index, Original, Rewritten};
use crate::instructions::{Instruction, Instructions};
use crate::module::{Body, Functions, Id, Module};
use crate::null_page::{self, Translation, UNMAPPED_BYTES};
use crate::origin::Followed;
use crate::patch::Patch;
use crate::reader::{Malformed, Read, Reader};

pub const OVERFLOW_FLAG: &str = "__skeletal_stack_overflow";
pub const UNMAPPED: &str = "__skeletal_unmapped";

const LOWEST_ADDRESS: &[u8] = b"__stack_low";
const BELOW_THE_POINTER: u32 = 128;
const GLOBAL_EXPORT: u8 = 3;
const CONSTANT: u8 = 0;
const MUTABLE: u8 = 1;

pub fn protect(module: &[u8]) -> Result<Vec<u8>, Malformed> {
    protect_and_follow(module, &mut Followed::default())
}

pub(crate) fn protect_and_follow(module: &[u8], followed: &mut Followed) -> Read<Vec<u8>> {
    let module = Module::read(module)?.without_custom_sections();
    let mut tried = followed.clone();
    if let Ok(protected) = write(&module, true, &mut tried) {
        *followed = tried;
        return Ok(protected);
    }
    write(&module, false, followed)
}

fn write(module: &Module, has_null_page: bool, followed: &mut Followed) -> Read<Vec<u8>> {
    let imported = module.imported()?.globals;
    let mut globals = module.section(Id::Global)?;
    let mut exports = module.section(Id::Export)?;
    let mut code = module.section(Id::Code)?;

    let lowest = exported_global(exports.clone(), LOWEST_ADDRESS)?
        .and_then(|index| index.defined_after(imported))
        .map_or(Ok(None), |at| constant_global(globals.clone(), at))?
        .map_or(0, i32::cast_unsigned);
    let global_count = globals.unsigned()?;
    if !globals.rest().starts_with(&[I32, MUTABLE]) {
        return Err(Malformed::Unsupported("first global"));
    }
    let pointer: Index<Global, Original> = Index::new(imported);
    let flag: Index<Global, Rewritten> = Index::new(imported + global_count);

    let mut added = vec![(OVERFLOW_FLAG, MUTABLE, 0)];
    let mut replaced = Vec::new();
    let mut functions = None;
    let mut floor = lowest;
    if has_null_page {
        added.push((UNMAPPED, CONSTANT, UNMAPPED_BYTES.cast_signed()));
        replaced.extend(null_page::sections(module)?);
        functions = Some(Functions::read(module)?);
        floor = floor.max(UNMAPPED_BYTES);
    }

    let mut new_globals = Vec::with_capacity(globals.rest().len() + 32);
    new_globals.unsigned(global_count + length(&added));
    new_globals.extend_from_slice(globals.rest());
    let mut new_exports = Vec::with_capacity(exports.rest().len() + 80);
    new_exports.unsigned(exports.unsigned()? + length(&added));
    new_exports.extend_from_slice(exports.rest());
    for (number, (name, mutable, value)) in (flag.number()..).zip(added) {
        new_globals.extend_from_slice(&[I32, mutable]);
        new_globals.extend(Code::default().constant(value).end().bytes());
        export(&mut new_exports, name, GLOBAL_EXPORT, number);
    }

    let set_and_check = Code::default()
        .set(pointer.unmoved())
        .get(pointer.unmoved())
        .constant(floor.saturating_add(BELOW_THE_POINTER).cast_signed())
        .when_less()
        .constant(1)
        .set(flag)
        .unreachable()
        .end()
        .bytes();
    let mut new_code = Vec::with_capacity(code.rest().len() * 3 / 2);
    let bodies = code.unsigned()?;
    new_code.unsigned(bodies);
    let mut checks = 0;
    for defined in 0..bodies as usize {
        let body = Body::read(&mut code)?;
        let mut patch = Patch::new(body.bytes);
        let mut translation = match &functions {
            Some(functions) => Some(Translation::new(functions.locals_of(defined, &body)?)),
            None => None,
        };
        let mut instructions = Instructions::new(body.instructions()?);
        while let Some(instruction) = instructions.next()? {
            let at = instructions.start()..instructions.position();
            if instruction == Instruction::SetGlobal(pointer) {
                patch.replace(at, |code| code.copied(&set_and_check));
                checks += 1;
            } else if let Some(translation) = &mut translation {
                translation.translate(&instruction, at, &mut patch)?;
            }
        }
        if let Some(translation) = translation {
            translation.declare_locals(&body, &mut patch)?;
        }
        patch.write_sized(&mut new_code);
        followed.body(&patch, body.start, &new_code);
    }
    if checks == 0 {
        return Err(Malformed::Unsupported("module that never moves its stack pointer"));
    }
    replaced.extend([(Id::Global, new_globals), (Id::Export, new_exports), (Id::Code, new_code)]);
    Ok(module.with(&replaced))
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
