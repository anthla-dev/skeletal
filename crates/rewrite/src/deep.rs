use std::collections::BTreeSet;
use std::ops::Range;

use crate::code::{Code, END, Emit, F64, I32, I32_CONST, export, import, length};
use crate::cycles::{self, Cycle};
use crate::index::{Function, Global, Index, Original, Rewritten, Type};
use crate::instructions::{Instruction, Instructions, skip_value_type};
use crate::module::{Body, Id, Module, vector};
use crate::origin::Followed;
use crate::patch::Patch;
use crate::reader::{Malformed, Read, Reader};

pub const HOPS: &str = "deep";
pub const ENTER: &str = "enter ";
pub const MOST_STACKS: u32 = 1024;
pub const STACK_BYTES: u32 = 500_000;

const FUNCTION_TYPE: u8 = 0x60;
const FIRST_SINGLE_BYTE_TYPE: u8 = 0x69;
const FUNCTION_EXPORT: u8 = 0;
const DECLARES: u8 = 3;
const FUNCTIONS: u8 = 0;

#[derive(Debug)]
struct Signature {
    parameters: Vec<u8>,
    results: Vec<u8>,
}

impl Signature {
    fn passes_through_script(&self) -> bool {
        self.results.len() <= 1 && self.parameters.iter().chain(&self.results).all(|kind| (F64..=I32).contains(kind))
    }
}

#[derive(Debug)]
struct Elements<'a> {
    offset: &'a [u8],
    functions: Vec<Index<Function, Original>>,
}

#[derive(Debug)]
enum Site {
    Call { number: Range<usize>, function: Index<Function, Original> },
    Reference { number: Range<usize>, function: Index<Function, Original> },
    Landing { at: usize },
}

#[derive(Debug)]
struct Analyzed<'a> {
    body: Body<'a>,
    locals: u32,
    calls: Vec<usize>,
    sites: Vec<Site>,
}

fn frame_bytes(locals: u32) -> i32 {
    i32::try_from(192 + 12 * i64::from(locals)).unwrap_or(i32::MAX)
}

fn after_return(stack_bytes: u32) -> i32 {
    i32::try_from(u64::from(stack_bytes) * 6 / 5).unwrap_or(i32::MAX)
}

fn read_signature(reader: &mut Reader) -> Read<Signature> {
    let value_type = |reader: &mut Reader| match reader.byte()? {
        kind if kind < FIRST_SINGLE_BYTE_TYPE => Err(Malformed::Unsupported("value type")),
        kind => Ok(kind),
    };
    if reader.byte()? != FUNCTION_TYPE {
        return Err(Malformed::Unsupported("type"));
    }
    Ok(Signature { parameters: reader.list(value_type)?, results: reader.list(value_type)? })
}

fn read_elements<'a>(reader: &mut Reader<'a>) -> Read<Elements<'a>> {
    if reader.unsigned()? != 0 {
        return Err(Malformed::Unsupported("element segment"));
    }
    let start = reader.position();
    if reader.byte()? != I32_CONST {
        return Err(Malformed::Unsupported("table offset"));
    }
    reader.skip_number()?;
    if reader.byte()? != END {
        return Err(Malformed::Unsupported("table offset"));
    }
    Ok(Elements { offset: reader.since(start), functions: reader.list(Index::read)? })
}

struct Program<'a> {
    imported_functions: u32,
    imported_globals: u32,
    signatures: Vec<Signature>,
    types: Vec<Index<Type, Original>>,
    elements: Vec<Elements<'a>>,
}

impl<'a> Program<'a> {
    fn read(module: &Module<'a>) -> Read<Self> {
        let imported = module.imported()?;
        Ok(Self {
            imported_functions: imported.functions,
            imported_globals: imported.globals,
            signatures: module.section(Id::Type)?.list(read_signature)?,
            types: module.section(Id::Function)?.list(Index::read)?,
            elements: module.find(Id::Element).map_or(Ok(Vec::new()), |mut elements| elements.list(read_elements))?,
        })
    }

    fn defined(&self, function: Index<Function, Original>) -> Option<usize> {
        function.defined_after(self.imported_functions)
    }

    fn type_of(&self, defined: usize) -> Read<Index<Type, Original>> {
        self.types.get(defined).copied().ok_or(Malformed::EndsEarly)
    }

    fn signature(&self, defined: usize) -> Read<&Signature> {
        self.signatures.get(self.type_of(defined)?.number() as usize).ok_or(Malformed::EndsEarly)
    }

    fn calls_through_type(&self, of: Index<Type, Original>) -> usize {
        self.types.len() + of.number() as usize
    }

    fn analyze(&self, defined: usize, body: Body<'a>) -> Read<Analyzed<'a>> {
        struct Open {
            is_loop: bool,
            catches: bool,
        }
        let mut calls = BTreeSet::new();
        let mut sites = Vec::new();
        let mut open: Vec<Open> = Vec::new();
        let mut instructions = Instructions::new(body.instructions()?);
        while let Some(instruction) = instructions.next()? {
            match instruction {
                Instruction::Block => open.push(Open { is_loop: false, catches: false }),
                Instruction::Loop => open.push(Open { is_loop: true, catches: false }),
                Instruction::TryTable(labels) => {
                    for label in labels {
                        let target = open.len().checked_sub(label as usize + 1).and_then(|at| open.get_mut(at));
                        match target {
                            Some(block) if !block.is_loop => block.catches = true,
                            _ => return Err(Malformed::Unsupported("catch")),
                        }
                    }
                    open.push(Open { is_loop: false, catches: false });
                }
                Instruction::End => {
                    if open.pop().is_some_and(|block| block.catches) {
                        sites.push(Site::Landing { at: instructions.position() });
                    }
                }
                Instruction::Call(function) => {
                    calls.extend(self.defined(function));
                    sites.push(Site::Call { number: instructions.operands()..instructions.position(), function });
                }
                Instruction::CallIndirect(through) => {
                    calls.insert(self.calls_through_type(through));
                }
                Instruction::Reference(function) => {
                    sites.push(Site::Reference { number: instructions.operands()..instructions.position(), function });
                }
                Instruction::SetGlobal(_) | Instruction::Other => {}
            }
        }
        let parameters = length(&self.signature(defined)?.parameters);
        let locals = body.locals.checked_add(parameters).ok_or(Malformed::NumberTooLarge)?;
        Ok(Analyzed { body, locals, calls: calls.into_iter().collect(), sites })
    }

    fn graph(&self, bodies: &[Analyzed]) -> Read<Vec<Vec<usize>>> {
        let mut edges: Vec<_> = bodies.iter().map(|body| body.calls.clone()).collect();
        edges.resize(self.types.len() + self.signatures.len(), Vec::new());
        let in_table: BTreeSet<_> = self
            .elements
            .iter()
            .flat_map(|part| &part.functions)
            .filter_map(|&function| self.defined(function))
            .collect();
        for function in in_table {
            let through = self.calls_through_type(self.type_of(function)?);
            edges.get_mut(through).ok_or(Malformed::EndsEarly)?.push(function);
        }
        Ok(edges)
    }
}

struct Plan {
    imported: u32,
    bodies: u32,
    cycles: Vec<Option<Cycle>>,
    recursive: Vec<usize>,
    hop_of: Vec<Option<u32>>,
    used: Index<Global, Rewritten>,
    limit: Index<Global, Rewritten>,
    stack_bytes: u32,
}

impl Plan {
    fn added(&self) -> u32 {
        length(&self.recursive)
    }

    fn hop(&self, number: u32) -> Index<Function, Rewritten> {
        Index::new(self.imported + number)
    }

    fn guard(&self, number: u32) -> Index<Function, Rewritten> {
        Index::new(self.imported + self.added() + self.bodies + number)
    }

    fn moved(&self, function: Index<Function, Original>) -> Index<Function, Rewritten> {
        let number = function.number();
        Index::new(if number < self.imported { number } else { number + self.added() })
    }

    fn guarded(&self, function: Index<Function, Original>) -> Index<Function, Rewritten> {
        let number = function.defined_after(self.imported).and_then(|defined| *self.hop_of.get(defined)?);
        number.map_or_else(|| self.moved(function), |number| self.guard(number))
    }

    fn cycle(&self, defined: usize) -> Option<Cycle> {
        self.cycles.get(defined).copied().flatten()
    }

    fn called(&self, function: Index<Function, Original>, from: usize) -> Index<Function, Rewritten> {
        let target = function.defined_after(self.imported).and_then(|defined| self.cycle(defined));
        if target.is_some() && target == self.cycle(from) { self.guarded(function) } else { self.moved(function) }
    }

    fn rewritten<'a>(&self, defined: usize, analyzed: &Analyzed<'a>) -> Read<Patch<'a>> {
        let Analyzed { body, locals, sites, .. } = analyzed;
        let mut patch = Patch::new(body.bytes);
        if sites.iter().any(|site| matches!(site, Site::Landing { .. })) {
            let mut reader = Reader::new(body.bytes);
            let groups = reader.unsigned()?;
            patch.replace(0..reader.position(), &Code::default().number(groups + 1).bytes());
            let note = Code::default().number(1).number(I32.into()).get(self.used).set_local(*locals);
            patch.insert(body.code, &note.bytes());
        }
        let restore = Code::default().get_local(*locals).set(self.used).bytes();
        for site in sites {
            let (number, target) = match site {
                Site::Landing { at } => {
                    patch.insert(*at, &restore);
                    continue;
                }
                Site::Call { number, function } => (number, self.called(*function, defined)),
                Site::Reference { number, function } => (number, self.guarded(*function)),
            };
            patch.replace(number.clone(), &Code::default().number(target.number()).bytes());
        }
        Ok(patch)
    }

    fn globals(&self, count: u32, globals: &Reader) -> Read<Vec<u8>> {
        let mut reader = Reader::new(globals.rest());
        let mut patch = Patch::new(globals.rest());
        for _ in 0..count {
            skip_value_type(&mut reader)?;
            reader.byte()?;
            let mut value = Instructions::new(reader);
            loop {
                match value.next()?.ok_or(Malformed::EndsEarly)? {
                    Instruction::End => break,
                    Instruction::Reference(function) => {
                        let target = Code::default().number(self.guarded(function).number());
                        patch.replace(value.operands()..value.position(), &target.bytes());
                    }
                    _ => {}
                }
            }
            reader = value.into_reader();
        }
        let mut out = Vec::new();
        out.unsigned(count + 2);
        patch.write(&mut out);
        counter(&mut out, 0);
        counter(&mut out, self.stack_bytes);
        Ok(out)
    }

    fn elements(&self, elements: &[Elements], bodies: &[Analyzed]) -> Option<Vec<u8>> {
        let referenced: BTreeSet<_> = bodies
            .iter()
            .flat_map(|body| &body.sites)
            .filter_map(|site| if let Site::Reference { function, .. } = site { Some(*function) } else { None })
            .map(|function| (self.guarded(function), self.moved(function)))
            .filter(|(guard, moved)| guard != moved)
            .map(|(guard, _)| guard.number())
            .collect();
        let declared = u32::from(!referenced.is_empty());
        if elements.is_empty() && referenced.is_empty() {
            return None;
        }
        let mut out = Vec::new();
        out.unsigned(length(elements) + declared);
        for Elements { offset, functions } in elements {
            out.push(0);
            out.extend_from_slice(offset);
            out.extend(vector(functions, |out, &function| out.unsigned(self.guarded(function).number())));
        }
        if declared == 1 {
            out.extend_from_slice(&[DECLARES, FUNCTIONS]);
            out.extend(vector(&referenced.into_iter().collect::<Vec<_>>(), |out, &guard| out.unsigned(guard)));
        }
        Some(out)
    }

    fn guard_body(
        &self,
        number: u32,
        function: Index<Function, Original>,
        signature: &Signature,
        locals: u32,
    ) -> Vec<u8> {
        let parameters = length(&signature.parameters);
        let level = parameters;
        let cost = frame_bytes(locals);
        let full = i32::try_from(self.stack_bytes).unwrap_or(i32::MAX);
        Code::default()
            .one_local(I32)
            .get(self.used)
            .constant(cost)
            .add()
            .tee_local(level)
            .set(self.used)
            .get_local(level)
            .get(self.limit)
            .when_greater_unsigned(signature.results.first().copied())
            .constant(0)
            .set(self.used)
            .constant(full)
            .set(self.limit)
            .call(self.hop(number), parameters)
            .constant(after_return(self.stack_bytes))
            .set(self.limit)
            .otherwise()
            .call(self.moved(function), parameters)
            .end()
            .get_local(level)
            .constant(cost)
            .subtract()
            .set(self.used)
            .end()
            .bytes()
    }
}

fn counter(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&[I32, 1]);
    out.extend(Code::default().constant(i32::try_from(value).unwrap_or(i32::MAX)).end().bytes());
}

fn hop_name(number: u32) -> String {
    format!("hop {number}")
}

pub fn deepen(module: &[u8], stack_bytes: u32) -> Result<Option<Vec<u8>>, Malformed> {
    deepen_and_follow(module, stack_bytes, &mut Followed::default())
}

pub(crate) fn deepen_and_follow(module: &[u8], stack_bytes: u32, followed: &mut Followed) -> Read<Option<Vec<u8>>> {
    let module = Module::read(module)?.without_custom_sections();
    let program = Program::read(&module)?;
    let mut code = module.section(Id::Code)?;
    let mut defined = 0..;
    let bodies = code.list(|reader| {
        let body = Body::read(reader)?;
        program.analyze(defined.next().unwrap_or(usize::MAX), body)
    })?;
    let cycles = cycles::find(&program.graph(&bodies)?);

    let mut recursive = Vec::new();
    let mut hop_of = vec![None; bodies.len()];
    for (function, hop) in hop_of.iter_mut().enumerate() {
        if cycles.get(function).copied().flatten().is_some() && program.signature(function)?.passes_through_script() {
            *hop = Some(length(&recursive));
            recursive.push(function);
        }
    }
    if recursive.is_empty() {
        return Ok(None);
    }

    let (global_count, globals) = module.items(Id::Global)?;
    let plan = Plan {
        imported: program.imported_functions,
        bodies: length(&bodies),
        cycles,
        hop_of,
        used: Index::new(program.imported_globals + global_count),
        limit: Index::new(program.imported_globals + global_count + 1),
        stack_bytes,
        recursive,
    };
    let original = |function: usize| {
        let number = u32::try_from(function).unwrap_or(u32::MAX);
        Index::<Function, Original>::new(plan.imported.saturating_add(number))
    };

    let (import_count, imports) = module.items(Id::Import)?;
    let mut new_imports = Vec::new();
    new_imports.unsigned(import_count + plan.added());
    new_imports.extend_from_slice(imports.rest());

    let mut new_functions = Vec::new();
    new_functions.unsigned(plan.bodies + plan.added());
    for of in &program.types {
        new_functions.unsigned(of.number());
    }

    let (export_count, mut exports) = module.items(Id::Export)?;
    let mut new_exports = Vec::new();
    new_exports.unsigned(export_count + plan.added());
    for _ in 0..export_count {
        new_exports.sized(exports.sized()?);
        let kind = exports.byte()?;
        new_exports.push(kind);
        let number = exports.unsigned()?;
        new_exports.unsigned(if kind == FUNCTION_EXPORT { plan.moved(Index::new(number)).number() } else { number });
    }

    let mut new_code = Vec::with_capacity(code.position() + code.position() / 8);
    new_code.unsigned(plan.bodies + plan.added());
    for (function, analyzed) in bodies.iter().enumerate() {
        let patch = plan.rewritten(function, analyzed)?;
        patch.write_sized(&mut new_code);
        followed.body(&patch, analyzed.body.start, &new_code);
    }

    for (number, &function) in (0..).zip(&plan.recursive) {
        let of = program.type_of(function)?;
        let locals = bodies.get(function).map_or(0, |body| body.locals);
        let name = hop_name(number);
        import(&mut new_imports, HOPS, &name, of.unmoved());
        new_functions.unsigned(of.number());
        export(&mut new_exports, &format!("{ENTER}{name}"), FUNCTION_EXPORT, plan.moved(original(function)).number());
        new_code.sized(&plan.guard_body(number, original(function), program.signature(function)?, locals));
    }

    let mut replaced = vec![
        (Id::Import, new_imports),
        (Id::Function, new_functions),
        (Id::Global, plan.globals(global_count, &globals)?),
        (Id::Export, new_exports),
        (Id::Code, new_code),
    ];
    replaced.extend(plan.elements(&program.elements, &bodies).map(|elements| (Id::Element, elements)));
    if let Some(mut start) = module.find(Id::Start) {
        let mut moved = Vec::new();
        moved.unsigned(plan.moved(Index::read(&mut start)?).number());
        replaced.push((Id::Start, moved));
    }
    Ok(Some(module.with(&replaced)))
}
