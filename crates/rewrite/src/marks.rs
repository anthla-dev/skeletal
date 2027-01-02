use crate::code::{Code, Emit, GLOBAL, export, global, length};
use crate::index::Index;
use crate::module::{Body, Id, Module};
use crate::patch::Patch;
use crate::reader::{Malformed, Reader};

pub const MARKS: &str = "marks";

pub fn mark(module: &[u8]) -> Result<Vec<u8>, Malformed> {
    let module = Module::read(module)?.without_custom_sections();
    let bodies = module.section(Id::Code)?.list(Body::read)?;
    let groups = length(&bodies).div_ceil(i32::BITS);
    let (_, mut exports) = module.longer(Id::Export, groups)?;
    let (globals, mut new_globals) = module.longer(Id::Global, groups)?;
    let first = module.imported()?.globals + globals;
    for group in 0..groups {
        global(&mut new_globals, true, 0);
        export(&mut exports, &format!("{MARKS} {group}"), GLOBAL, first + group);
    }
    let mut code = Vec::new();
    code.unsigned(length(&bodies));
    for (body, number) in bodies.iter().zip(0..) {
        let group = Index::new(first + number / i32::BITS);
        let mut patch = Patch::new(body.bytes);
        patch.insert(body.code, |code: Code| code.get(group).constant(1 << (number % i32::BITS)).or().set(group));
        patch.write_sized(&mut code);
    }
    Ok(module.with(&[(Id::Global, new_globals), (Id::Export, exports), (Id::Code, code)]))
}

pub fn function_sizes(module: &[u8]) -> Result<Vec<usize>, Malformed> {
    Module::read(module)?.section(Id::Code)?.list(|reader: &mut Reader| Ok(reader.sized()?.len()))
}
