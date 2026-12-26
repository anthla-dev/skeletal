#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

use std::ops::Range;

use gimli::write::{
    Address, AttributeValue, Dwarf, EndianVec, FileId, LineProgram, LineString, RangeList, Sections, Unit, UnitEntryId,
};
use gimli::{Encoding, Format, LineEncoding, LittleEndian};
use locate::crash;
use proptest::prelude::*;

const FILES: [(&str, &str); 4] =
    [("", "main.cpp"), (".", "tree.h"), ("/usr/include/c++/v1", "vector.h"), ("/usr/include/c++/v1", "tree.h")];
const OURS: [Option<&str>; 2] = [None, Some("tree.h")];
const NAMES: [&str; 3] = ["main.cpp", "tree.h", "unused.h"];
const NOPS: u32 = 300;
const FIRST_NOP: u32 = 4;
const MOST: usize = 4;

#[derive(Debug, Clone, Copy)]
struct Spot {
    file: usize,
    line: u32,
}

#[derive(Debug, Clone)]
struct Call {
    ranges: Vec<Range<u32>>,
    from: Spot,
    inside: Vec<Call>,
}

#[derive(Debug, Clone)]
struct Function {
    range: Range<u32>,
    rows: Vec<(u32, Spot)>,
    calls: Vec<Call>,
}

struct Chance<'a>(std::slice::Iter<'a, u32>);

impl Chance<'_> {
    fn below(&mut self, most: u32) -> u32 {
        self.0.next().copied().unwrap_or(0) % most.max(1)
    }

    fn spot(&mut self) -> Spot {
        Spot { file: self.below(4) as usize, line: self.below(90) * [1, 1, 50][self.below(3) as usize] }
    }

    fn calls(&mut self, within: &Range<u32>, depth: u32) -> Vec<Call> {
        let mut calls = Vec::new();
        let mut at = within.start;
        while depth < 6 && calls.len() < 3 && at < within.end {
            let start = at + self.below(5);
            let end = start + 1 + self.below(within.end - within.start);
            if end > within.end {
                break;
            }
            let later = end + 1..end + 3;
            let split = self.below(3) == 0 && later.end <= within.end;
            let inside = self.calls(&(start..end), depth + 1);
            at = if split { later.end } else { end };
            let ranges = std::iter::once(start..end).chain(split.then_some(later)).collect();
            calls.push(Call { ranges, from: self.spot(), inside });
        }
        calls
    }

    fn function(&mut self, range: Range<u32>) -> Function {
        let mut rows = Vec::new();
        let mut at = range.start + self.below(3);
        while at < range.end && rows.len() < 80 {
            rows.push((at, self.spot()));
            at += self.below(9);
        }
        Function { calls: self.calls(&range, 0), range, rows }
    }

    fn two_functions(&mut self) -> [Function; 2] {
        let middle = FIRST_NOP + 1 + self.below(NOPS - 20);
        [self.function(FIRST_NOP..middle), self.function(middle + 2..FIRST_NOP + NOPS)]
    }
}

impl Function {
    fn lines_at(&self, at: u32) -> Vec<(Option<&'static str>, u32)> {
        if !self.range.contains(&at) {
            return Vec::new();
        }
        let row = self.rows.iter().rev().find(|&&(from, spot)| from <= at && spot.line > 0).map(|&(_, spot)| spot);
        let mut calls = Vec::new();
        let mut around = &self.calls;
        while let Some(call) = around.iter().find(|call| call.ranges.iter().any(|range| range.contains(&at))) {
            calls.push(call.from);
            around = &call.inside;
        }
        let ours = |spot: Spot| OURS.get(spot.file).filter(|_| spot.line > 0).map(|&file| (file, spot.line));
        let mut lines: Vec<_> = Vec::new();
        for line in row.into_iter().chain(calls.into_iter().rev()).filter_map(ours) {
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
        lines.truncate(MOST);
        lines
    }
}

fn address(at: u32) -> AttributeValue {
    AttributeValue::Address(Address::Constant(at.into()))
}

#[derive(Debug, Clone, Copy)]
enum From {
    Zero,
    TheUnit(u32),
    TheList(u32),
}

fn write_ranges(from: From, ranges: &[Range<u32>]) -> RangeList {
    use gimli::write::Range::{BaseAddress, OffsetPair, StartEnd};
    let constant = |at: u32| Address::Constant(at.into());
    let absolute = |range: &Range<u32>| StartEnd { begin: constant(range.start), end: constant(range.end) };
    let relative = |to: u32| {
        move |range: &Range<u32>| OffsetPair { begin: (range.start - to).into(), end: (range.end - to).into() }
    };
    RangeList(match from {
        From::Zero => ranges.iter().map(absolute).collect(),
        From::TheUnit(base) => ranges.iter().map(relative(base)).collect(),
        From::TheList(base) => {
            std::iter::once(BaseAddress { address: constant(base) }).chain(ranges.iter().map(relative(base))).collect()
        }
    })
}

fn write_call(unit: &mut Unit, files: &[FileId], from: From, parent: UnitEntryId, call: &Call) {
    let entry = unit.add(parent, gimli::DW_TAG_inlined_subroutine);
    if let [only] = &call.ranges[..] {
        unit.get_mut(entry).set(gimli::DW_AT_low_pc, address(only.start));
        let size = AttributeValue::Data4(only.end - only.start);
        unit.get_mut(entry).set(gimli::DW_AT_high_pc, if only.start % 2 == 0 { size } else { address(only.end) });
    } else {
        let ranges = unit.ranges.add(write_ranges(from, &call.ranges));
        unit.get_mut(entry).set(gimli::DW_AT_ranges, AttributeValue::RangeListRef(ranges));
    }
    unit.get_mut(entry).set(gimli::DW_AT_call_file, AttributeValue::FileIndex(Some(files[call.from.file])));
    unit.get_mut(entry).set(gimli::DW_AT_call_line, AttributeValue::Udata(call.from.line.into()));
    for inside in &call.inside {
        write_call(unit, files, from, entry, inside);
    }
}

fn write_unit(dwarf: &mut Dwarf, function: &Function, line_encoding: LineEncoding, chance: &mut Chance) {
    let encoding = Encoding { format: Format::Dwarf32, version: 4, address_size: 4 };
    let text = |text: &str| LineString::String(text.into());
    let mut lines = LineProgram::new(encoding, line_encoding, text("/"), None, text("main.cpp"), None);
    let files = FILES.map(|(folder, name)| {
        let folder = if folder.is_empty() { lines.default_directory() } else { lines.add_directory(text(folder)) };
        lines.add_file(text(name), folder, None)
    });
    lines.begin_sequence(Some(Address::Constant(function.range.start.into())));
    for &(at, spot) in &function.rows {
        let row = lines.row();
        row.address_offset = u64::from(at - function.range.start);
        row.file = files[spot.file];
        row.line = spot.line.into();
        row.column = chance.below(200).into();
        row.is_statement = chance.below(2) == 0;
        row.prologue_end = chance.below(9) == 0;
        row.discriminator = chance.below(3).into();
        lines.generate_row();
    }
    lines.end_sequence(u64::from(function.range.end - function.range.start));
    let id = dwarf.units.add(Unit::new(encoding, lines));
    let unit = dwarf.units.get_mut(id);
    let root = unit.root();
    unit.get_mut(root).set(gimli::DW_AT_name, AttributeValue::String(b"main.cpp".to_vec()));
    let start = function.range.start;
    let from = [From::Zero, From::TheUnit(start), From::TheList(start)][chance.below(3) as usize];
    unit.get_mut(root).set(gimli::DW_AT_low_pc, address(if let From::TheUnit(start) = from { start } else { 0 }));
    let entry = unit.add(root, gimli::DW_TAG_subprogram);
    unit.get_mut(entry).set(gimli::DW_AT_low_pc, address(function.range.start));
    unit.get_mut(entry).set(gimli::DW_AT_high_pc, address(function.range.end));
    unit.get_mut(entry).set(gimli::DW_AT_external, AttributeValue::Flag(true));
    unit.get_mut(entry).set(gimli::DW_AT_const_value, AttributeValue::Block(vec![1, 2, 3]));
    unit.get_mut(entry).set(gimli::DW_AT_decl_column, AttributeValue::Sdata(-7));
    for call in &function.calls {
        write_call(unit, &files, from, entry, call);
    }
}

fn number(mut value: usize) -> Vec<u8> {
    let mut out = Vec::new();
    while value > 0x7F {
        out.push(u8::try_from(value & 0x7F).unwrap() | 0x80);
        value >>= 7;
    }
    out.push(u8::try_from(value).unwrap());
    out
}

fn section(id: u8, payload: &[u8]) -> Vec<u8> {
    [vec![id], number(payload.len()), payload.to_vec()].concat()
}

struct Program {
    module: Vec<u8>,
    code: u32,
}

fn program(functions: &[Function], line_encoding: LineEncoding, chance: &mut Chance) -> Program {
    let mut dwarf = Dwarf::new();
    for function in functions {
        write_unit(&mut dwarf, function, line_encoding, chance);
    }
    let mut sections = Sections::new(EndianVec::new(LittleEndian));
    dwarf.write(&mut sections).unwrap();
    let body = [vec![0], vec![1; NOPS as usize], vec![0x0B]].concat();
    let code = section(10, &[vec![1], number(body.len()), body].concat());
    let mut module = [b"\0asm\x01\0\0\0".to_vec(), section(1, &[1, 0x60, 0, 0]), section(3, &[1, 0]), code].concat();
    let start = module.len() - (FIRST_NOP + NOPS + 1) as usize;
    let written = sections.for_each(|id, data| -> Result<(), gimli::write::Error> {
        let name = id.name();
        module.extend(section(0, &[number(name.len()), name.into(), data.slice().to_vec()].concat()));
        Ok(())
    });
    written.unwrap();
    Program { module, code: u32::try_from(start).unwrap() }
}

impl Program {
    fn lines_at(&self, at: u32) -> Vec<(Option<&str>, u32)> {
        let stack = format!("RuntimeError: x\n    at wasm://wasm/1a23c6f2:wasm-function[0]:{:#x}", self.code + at);
        let places = crash(&self.module, false, &stack, |name| NAMES.contains(&name));
        places.iter().map(|place| (place.file, place.line)).collect()
    }
}

fn encodings() -> impl Strategy<Value = LineEncoding> {
    (-12..=0_i8, 13..30_u8).prop_map(|(line_base, line_range)| LineEncoding {
        line_base,
        line_range,
        ..LineEncoding::default()
    })
}

fn seeds() -> impl Strategy<Value = Vec<u32>> {
    prop::collection::vec(any::<u32>(), 50..900)
}

#[test]
fn enough_of_what_is_written_is_nested_and_ours() {
    let mut noise = 0x2545_F491_4F6C_DD1D_u64;
    let mut random = || {
        noise ^= noise << 13;
        noise ^= noise >> 7;
        noise ^= noise << 17;
        u32::try_from(noise >> 32).unwrap()
    };
    let mut counts = [0; MOST + 1];
    for _ in 0..200 {
        let seed: Vec<_> = (0..600).map(|_| random()).collect();
        for function in Chance(seed.iter()).two_functions() {
            for at in function.range.clone() {
                counts[function.lines_at(at).len()] += 1;
            }
        }
    }
    assert!(counts.iter().all(|&count| count > 500), "{counts:?}");
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 400, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn every_address_leads_to_the_lines_that_were_written(seed in seeds(), encoding in encodings()) {
        let mut chance = Chance(seed.iter());
        let functions = chance.two_functions();
        let program = program(&functions, encoding, &mut chance);
        for at in 0..=FIRST_NOP + NOPS {
            let expected: Vec<_> = functions.iter().flat_map(|function| function.lines_at(at)).collect();
            prop_assert_eq!(program.lines_at(at), expected, "at {}", at);
        }
    }

    #[test]
    fn damaged_debug_information_never_crashes_it(
        seed in seeds(), damage in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..6), cut: bool
    ) {
        let mut chance = Chance(seed.iter());
        let functions = chance.two_functions();
        let mut program = program(&functions, LineEncoding::default(), &mut chance);
        let debug = (program.code + FIRST_NOP + NOPS + 1) as usize;
        for (at, byte) in damage {
            let at = debug + at.index(program.module.len() - debug);
            if cut { program.module.truncate(at.max(debug + 1)) } else { program.module[at] = byte }
        }
        for at in (0..FIRST_NOP + NOPS).step_by(17) {
            let _ = program.lines_at(at);
        }
    }
}
