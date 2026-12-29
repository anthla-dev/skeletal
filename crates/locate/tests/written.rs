#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

mod support;

use std::ops::Range;

use gimli::LineEncoding;
use locate::{Trace, crash};
use proptest::prelude::*;
use rewrite::Changes;
use support::{Call, Function, Spot, Written, write};

const OURS: [Option<&str>; 2] = [None, Some("tree.h")];
const NAMES: [&str; 3] = ["main.cpp", "tree.h", "unused.h"];
const NOPS: u32 = 300;
const FIRST_NOP: u32 = 4;
const MOST: usize = 4;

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

struct Program(Written);

fn program(functions: &[Function], line_encoding: LineEncoding, chance: &mut Chance) -> Program {
    let body = [vec![0], vec![1; NOPS as usize], vec![0x0B]].concat();
    Program(write(&[body], functions, line_encoding, &mut |most| chance.below(most)))
}

impl Program {
    fn lines_at(&self, at: u32) -> Vec<(Option<&str>, u32)> {
        let stack = format!("RuntimeError: x\n    at wasm://wasm/1a23c6f2:wasm-function[0]:{:#x}", self.0.code + at);
        let places = crash(&self.0.module, Changes::default(), &Trace::of(&stack), |name| NAMES.contains(&name));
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
        let debug = (program.0.code + FIRST_NOP + NOPS + 1) as usize;
        for (at, byte) in damage {
            let at = debug + at.index(program.0.module.len() - debug);
            if cut { program.0.module.truncate(at.max(debug + 1)) } else { program.0.module[at] = byte }
        }
        for at in (0..FIRST_NOP + NOPS).step_by(17) {
            let _ = program.lines_at(at);
        }
    }
}
