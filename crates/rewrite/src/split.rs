use std::iter::zip;
use std::ops::Range;

use crate::code::{CALL, Code, Emit, FUNCTION, GLOBAL, MEMORY, OF_FUNCTIONS, TABLE, export, global, import, length};
use crate::index::{Function, Global, Index, Original, Rewritten, Type};
use crate::instructions::{Instruction, Instructions, skip_value_type};
use crate::module::{Body, Elements, FUNCTION_TYPE, Functions, HAS_MOST, Id, Module, skip_limits, vector};
use crate::patch::Patch;
use crate::reader::{Malformed, Read, Reader};

const MAIN: &str = "main";
const REST: &str = "rest";
const ATTACH: &str = "attach";

const AT_THE_START: u8 = 0;
const WHEN_ASKED: u8 = 1;
const INTO_ANY_TABLE: u8 = 2;
const FUNCTIONS: u8 = 0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parts {
    pub main: Vec<u8>,
    pub data: Vec<u8>,
    pub rest: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Main,
    Rest,
}

#[derive(Debug)]
struct Call {
    at: Range<usize>,
    function: Index<Function, Original>,
}

#[derive(Debug)]
struct Export<'a> {
    name: &'a [u8],
    kind: u8,
    number: u32,
}

#[derive(Debug, Clone, Copy)]
struct Shared<'a> {
    kind: u8,
    number: u32,
    of: &'a [u8],
}

fn read_calls(body: &Body) -> Read<Vec<Call>> {
    let mut calls = Vec::new();
    let mut instructions = Instructions::new(body.instructions()?);
    while let Some(instruction) = instructions.next()? {
        match instruction {
            Instruction::Call(function) if instructions.op() == CALL => {
                calls.push(Call { at: instructions.start()..instructions.position(), function });
            }
            Instruction::Call(_) => return Err(Malformed::Unsupported("tail call")),
            Instruction::Reference(_) => return Err(Malformed::Unsupported("reference to a function")),
            Instruction::Segment => return Err(Malformed::Unsupported("use of a segment")),
            _ => {}
        }
    }
    Ok(calls)
}

fn read_export<'a>(reader: &mut Reader<'a>) -> Read<Export<'a>> {
    Ok(Export { name: reader.sized()?, kind: reader.byte()?, number: reader.unsigned()? })
}

fn skip_first_value(reader: &mut Reader) -> Read<()> {
    let mut value = Instructions::new(reader.clone());
    loop {
        match value.next()? {
            Some(Instruction::End) => break,
            Some(Instruction::Reference(_)) | None => return Err(Malformed::Unsupported("first value of a global")),
            Some(_) => {}
        }
    }
    *reader = value.into_reader();
    Ok(())
}

fn read_shared<'a>(module: &Module<'a>) -> Read<Vec<Shared<'a>>> {
    let mut shared = Vec::new();
    for (id, kind) in [(Id::Memory, MEMORY), (Id::Table, TABLE), (Id::Global, GLOBAL)] {
        let (count, mut items) = module.items(id)?;
        for number in 0..count {
            let start = items.position();
            if kind != MEMORY {
                skip_value_type(&mut items)?;
            }
            if kind == GLOBAL { items.byte().map(drop) } else { skip_limits(&mut items) }?;
            shared.push(Shared { kind, number, of: items.since(start) });
            if kind == GLOBAL {
                skip_first_value(&mut items)?;
            }
        }
    }
    Ok(shared)
}

struct Program<'a> {
    imported: u32,
    tables: u32,
    globals: u32,
    functions: Functions,
    bodies: Vec<(Body<'a>, Vec<Call>)>,
    elements: Vec<Elements<'a>>,
    exports: Vec<Export<'a>>,
    shared: Vec<Shared<'a>>,
}

impl<'a> Program<'a> {
    fn read(module: &Module<'a>) -> Read<Self> {
        let count = |id: Id| module.items(id).map(|(count, _)| count);
        let imported = module.imported()?.functions;
        if count(Id::Import)? != imported {
            return Err(Malformed::Unsupported("module that imports more than functions"));
        }
        if count(Id::Memory)? != 1 {
            return Err(Malformed::Unsupported("number of memories"));
        }
        if [Id::Start, Id::DataCount, Id::Tag].into_iter().any(|id| module.find(id).is_some()) {
            return Err(Malformed::Unsupported("module with this section"));
        }
        let read_body = |reader: &mut Reader<'a>| {
            let body = Body::read(reader)?;
            Ok((body, read_calls(&body)?))
        };
        Ok(Self {
            imported,
            tables: count(Id::Table)?,
            globals: count(Id::Global)?,
            functions: Functions::read(module)?,
            bodies: module.section(Id::Code)?.list(read_body)?,
            elements: module.find(Id::Element).map_or(Ok(Vec::new()), |mut elements| elements.list(Elements::read))?,
            exports: module.find(Id::Export).map_or(Ok(Vec::new()), |mut exports| exports.list(read_export))?,
            shared: read_shared(module)?,
        })
    }

    fn defined(&self, function: Index<Function, Original>) -> Option<usize> {
        function.defined_after(self.imported)
    }

    fn known_outside(&self) -> impl Iterator<Item = Index<Function, Original>> {
        let exported = self.exports.iter().filter(|export| export.kind == FUNCTION);
        let in_tables = self.elements.iter().flat_map(|part| part.functions.iter().copied());
        in_tables.chain(exported.map(|export| Index::new(export.number)))
    }
}

type Numbers = Vec<Option<u32>>;

fn number(first: u32, is_counted: impl Iterator<Item = bool>) -> (Numbers, u32) {
    let mut next = first;
    let mut give = || {
        next += 1;
        next - 1
    };
    let numbers = is_counted.map(|is_counted| is_counted.then(&mut give)).collect();
    (numbers, next)
}

fn get(numbers: &Numbers, at: usize) -> Read<u32> {
    numbers.get(at).copied().flatten().ok_or(Malformed::EndsEarly)
}

enum Target {
    Here(Index<Function, Rewritten>),
    Across { slot: u32, table: u32, of: Index<Type, Rewritten> },
}

impl Target {
    fn call(&self, code: Code) -> Code {
        match *self {
            Self::Here(function) => code.call(function, 0),
            Self::Across { slot, table, of } => code.constant(slot.cast_signed()).call_through(table, of),
        }
    }
}

struct Plan<'p> {
    program: &'p Program<'p>,
    parts: Vec<Part>,
    in_main: Numbers,
    in_rest: Numbers,
    slots: Numbers,
    slots_into_main: u32,
    table_of_slots: Vec<u8>,
    ensure: Index<Function, Rewritten>,
}

impl<'p> Plan<'p> {
    fn new(program: &'p Program<'p>, often: &[bool]) -> Self {
        let part = |at: usize| if often.get(at) == Some(&true) { Part::Main } else { Part::Rest };
        let parts: Vec<_> = (0..program.bodies.len()).map(part).collect();
        let mut crossed = vec![false; parts.len()];
        let mut call = |function: Index<Function, Original>, from: Part| {
            let called = program.defined(function).and_then(|at| parts.get(at).zip(crossed.get_mut(at)));
            if let Some((&part, is_crossed)) = called {
                *is_crossed |= part != from;
            }
        };
        for ((_, calls), &from) in zip(&program.bodies, &parts) {
            for Call { function, .. } in calls {
                call(*function, from);
            }
        }
        for function in program.known_outside() {
            call(function, Part::Main);
        }

        let those = |is_counted: fn(Part, bool) -> bool| {
            zip(&parts, &crossed).map(move |(&part, &is_crossed)| is_counted(part, is_crossed))
        };
        let first = program.imported;
        let (in_main, ensure) = number(first + 1, those(|part, is_crossed| part == Part::Main || is_crossed));
        let (in_rest, _) = number(first, those(|part, _| part == Part::Rest));
        let (into_main, slots_into_main) = number(0, those(|part, is_crossed| part == Part::Main && is_crossed));
        let (into_rest, slots) = number(slots_into_main, those(|part, is_crossed| part == Part::Rest && is_crossed));
        let mut table_of_slots = vec![OF_FUNCTIONS];
        for limit in [HAS_MOST, slots, slots] {
            table_of_slots.unsigned(limit);
        }
        Self {
            program,
            in_main,
            in_rest,
            slots: zip(into_main, into_rest).map(|(into_main, into_rest)| into_main.or(into_rest)).collect(),
            slots_into_main,
            table_of_slots,
            ensure: Index::new(ensure),
            parts,
        }
    }

    fn members(&self, part: Part) -> impl Iterator<Item = usize> {
        zip(0.., &self.parts).filter(move |&(_, &of)| of == part).map(|(at, _)| at)
    }

    fn in_slots(&self, part: Part) -> Vec<u32> {
        let numbers = if part == Part::Main { &self.in_main } else { &self.in_rest };
        let has_slot = |&at: &usize| get(&self.slots, at).is_ok();
        self.members(part).filter(has_slot).filter_map(|at| get(numbers, at).ok()).collect()
    }

    fn number_in_main(&self, function: Index<Function, Original>) -> Read<u32> {
        self.program.defined(function).map_or(Ok(function.number()), |at| get(&self.in_main, at))
    }

    fn across(&self, at: usize) -> Read<Target> {
        let of = self.program.functions.type_of(at)?.unmoved();
        Ok(Target::Across { slot: get(&self.slots, at)?, table: self.program.tables, of })
    }

    fn target(&self, from: Part, function: Index<Function, Original>) -> Read<Target> {
        let number = match self.program.defined(function) {
            Some(at) if from == Part::Rest && self.parts.get(at) == Some(&Part::Main) => return self.across(at),
            Some(at) if from == Part::Rest => get(&self.in_rest, at)?,
            _ => self.number_in_main(function)?,
        };
        Ok(Target::Here(Index::new(number)))
    }

    fn shared(&self) -> impl Iterator<Item = (String, Shared<'_>)> {
        let slots = Shared { kind: TABLE, number: self.program.tables, of: &self.table_of_slots };
        zip(0.., self.program.shared.iter().copied().chain([slots])).map(|(at, it)| (format!("shared {at}"), it))
    }

    fn write_function(&self, at: usize, part: Part, out: &mut Vec<u8>) -> Read<()> {
        let (body, calls) = self.program.bodies.get(at).ok_or(Malformed::EndsEarly)?;
        let mut patch = Patch::new(body.bytes);
        for Call { at, function } in calls {
            let target = self.target(part, *function)?;
            patch.replace(at.clone(), |code| target.call(code));
        }
        patch.write_sized(out);
        Ok(())
    }

    fn write_stand_in(&self, at: usize, out: &mut Vec<u8>) -> Read<()> {
        let parameters = length(&self.program.functions.signature(at)?.parameters);
        let code = (0..parameters).fold(Code::default().number(0).call(self.ensure, 0), Code::get_local);
        out.sized(&self.across(at)?.call(code).end().bytes());
        Ok(())
    }

    fn write_ensure(&self, out: &mut Vec<u8>) {
        let is_attached = Index::<Global, Rewritten>::new(self.program.globals);
        let code = Code::default().number(0).get(is_attached).when_zero();
        let code = code.constant(0).constant(0).constant(self.slots_into_main.cast_signed());
        let code = code.fill_table(length(&self.program.elements), self.program.tables);
        let code = code.call(Index::new(self.program.imported), 0).constant(1).set(is_attached);
        out.sized(&code.end().end().bytes());
    }

    fn exports(&self) -> Read<Vec<u8>> {
        let mut exports = Vec::new();
        exports.unsigned(length(&self.program.exports) + length(&self.program.shared) + 1);
        for &Export { name, kind, number } in &self.program.exports {
            exports.sized(name);
            exports.push(kind);
            exports.unsigned(if kind == FUNCTION { self.number_in_main(Index::new(number))? } else { number });
        }
        for (name, Shared { kind, number, .. }) in self.shared() {
            export(&mut exports, &name, kind, number);
        }
        Ok(exports)
    }

    fn elements(&self) -> Read<Vec<u8>> {
        let mut elements = Vec::new();
        elements.unsigned(length(&self.program.elements) + 1);
        for Elements { offset, functions } in &self.program.elements {
            let numbers = functions.iter().map(|&function| self.number_in_main(function)).collect::<Read<Vec<_>>>()?;
            elements.push(AT_THE_START);
            elements.extend_from_slice(offset);
            elements.extend(numbered(&numbers));
        }
        elements.extend_from_slice(&[WHEN_ASKED, FUNCTIONS]);
        elements.extend(numbered(&self.in_slots(Part::Main)));
        Ok(elements)
    }

    fn main(&self, module: &Module) -> Read<Vec<u8>> {
        let (types, mut new_types) = module.longer(Id::Type, 1)?;
        new_types.extend_from_slice(&[FUNCTION_TYPE, 0, 0]);
        let (_, mut imports) = module.longer(Id::Import, 1)?;
        import(&mut imports, REST, ATTACH, Index::new(types));
        let (_, mut tables) = module.longer(Id::Table, 1)?;
        tables.extend_from_slice(&self.table_of_slots);
        let (_, mut globals) = module.longer(Id::Global, 1)?;
        global(&mut globals, true, 0);

        let (mut functions, mut code) = (Vec::new(), Vec::new());
        let count = self.ensure.number() - self.program.imported;
        functions.unsigned(count);
        code.unsigned(count);
        for (at, part) in zip(0.., &self.parts).filter(|&(at, _)| get(&self.in_main, at).is_ok()) {
            functions.unsigned(self.program.functions.type_of(at)?.number());
            match part {
                Part::Main => self.write_function(at, Part::Main, &mut code),
                Part::Rest => self.write_stand_in(at, &mut code),
            }?;
        }
        functions.unsigned(types);
        self.write_ensure(&mut code);

        Ok(Module::default().with(&[
            (Id::Type, new_types),
            (Id::Import, imports),
            (Id::Function, functions),
            (Id::Table, tables),
            (Id::Memory, module.section(Id::Memory)?.rest().to_vec()),
            (Id::Global, globals),
            (Id::Export, self.exports()?),
            (Id::Element, self.elements()?),
            (Id::Code, code),
        ]))
    }

    fn data(&self, module: &Module) -> Vec<u8> {
        let memory: Vec<_> = self.shared().filter(|(_, shared)| shared.kind == MEMORY).collect();
        let data = module.find(Id::Data).map_or_else(|| vec![0], |data| data.rest().to_vec());
        Module::default().with(&[(Id::Import, vector(&memory, import_shared)), (Id::Data, data)])
    }

    fn rest(&self, module: &Module) -> Read<Vec<u8>> {
        let shared: Vec<_> = self.shared().collect();
        let (_, mut imports) = module.longer(Id::Import, length(&shared))?;
        for shared in &shared {
            import_shared(&mut imports, shared);
        }

        let mut elements = vec![1, INTO_ANY_TABLE];
        elements.unsigned(self.program.tables);
        elements.extend(Code::default().constant(self.slots_into_main.cast_signed()).end().bytes());
        elements.push(FUNCTIONS);
        elements.extend(numbered(&self.in_slots(Part::Rest)));

        let members: Vec<_> = self.members(Part::Rest).collect();
        let (mut functions, mut code) = (Vec::new(), Vec::new());
        functions.unsigned(length(&members));
        code.unsigned(length(&members));
        for at in members {
            functions.unsigned(self.program.functions.type_of(at)?.number());
            self.write_function(at, Part::Rest, &mut code)?;
        }
        Ok(Module::default().with(&[
            (Id::Type, module.section(Id::Type)?.rest().to_vec()),
            (Id::Import, imports),
            (Id::Function, functions),
            (Id::Element, elements),
            (Id::Code, code),
        ]))
    }
}

fn numbered(functions: &[u32]) -> Vec<u8> {
    vector(functions, |out, &function| out.unsigned(function))
}

fn import_shared(out: &mut Vec<u8>, (name, shared): &(String, Shared)) {
    out.text(MAIN);
    out.text(name);
    out.push(shared.kind);
    out.extend_from_slice(shared.of);
}

pub fn split(module: &[u8], often: &[bool]) -> Result<Parts, Malformed> {
    let module = Module::read(module)?.without_custom_sections();
    let program = Program::read(&module)?;
    let plan = Plan::new(&program, often);
    Ok(Parts { main: plan.main(&module)?, data: plan.data(&module), rest: plan.rest(&module)? })
}
