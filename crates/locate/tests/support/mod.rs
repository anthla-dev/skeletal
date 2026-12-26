#![allow(dead_code, unreachable_pub, clippy::indexing_slicing, clippy::unwrap_used)]

use std::ops::Range;

use gimli::write::{
    Address, AttributeValue, Dwarf, EndianVec, FileId, LineProgram, LineString, RangeList, Sections, Unit, UnitEntryId,
};
use gimli::{Encoding, Format, LineEncoding, LittleEndian};

pub const FILES: [(&str, &str); 4] =
    [("", "main.cpp"), (".", "tree.h"), ("/usr/include/c++/v1", "vector.h"), ("/usr/include/c++/v1", "tree.h")];
#[derive(Debug, Clone, Copy)]
pub struct Spot {
    pub file: usize,
    pub line: u32,
}

#[derive(Debug, Clone)]
pub struct Call {
    pub ranges: Vec<Range<u32>>,
    pub from: Spot,
    pub inside: Vec<Call>,
}

#[derive(Debug, Clone)]
pub struct Function {
    pub range: Range<u32>,
    pub rows: Vec<(u32, Spot)>,
    pub calls: Vec<Call>,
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

fn write_unit(dwarf: &mut Dwarf, function: &Function, line_encoding: LineEncoding, below: &mut impl FnMut(u32) -> u32) {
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
        row.column = below(200).into();
        row.is_statement = below(2) == 0;
        row.prologue_end = below(9) == 0;
        row.discriminator = below(3).into();
        lines.generate_row();
    }
    lines.end_sequence(u64::from(function.range.end - function.range.start));
    let id = dwarf.units.add(Unit::new(encoding, lines));
    let unit = dwarf.units.get_mut(id);
    let root = unit.root();
    unit.get_mut(root).set(gimli::DW_AT_name, AttributeValue::String(b"main.cpp".to_vec()));
    let start = function.range.start;
    let from = [From::Zero, From::TheUnit(start), From::TheList(start)][below(3) as usize];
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

pub struct Written {
    pub module: Vec<u8>,
    pub code: u32,
}

pub fn write(
    bodies: &[Vec<u8>],
    functions: &[Function],
    line_encoding: LineEncoding,
    below: &mut impl FnMut(u32) -> u32,
) -> Written {
    let mut dwarf = Dwarf::new();
    for function in functions {
        write_unit(&mut dwarf, function, line_encoding, below);
    }
    let mut sections = Sections::new(EndianVec::new(LittleEndian));
    dwarf.write(&mut sections).unwrap();
    let count = u8::try_from(bodies.len()).unwrap();
    let sized = bodies.iter().flat_map(|body| [number(body.len()), body.clone()].concat());
    let code: Vec<_> = std::iter::once(count).chain(sized).collect();
    let types = section(3, &[vec![count], vec![0; bodies.len()]].concat());
    let mut module = [b"\0asm\x01\0\0\0".to_vec(), section(1, &[1, 0x60, 0, 0]), types, section(10, &code)].concat();
    let start = u32::try_from(module.len() - code.len()).unwrap();
    let written = sections.for_each(|id, data| -> Result<(), gimli::write::Error> {
        let name = id.name();
        module.extend(section(0, &[number(name.len()), name.into(), data.slice().to_vec()].concat()));
        Ok(())
    });
    written.unwrap();
    Written { module, code: start }
}
