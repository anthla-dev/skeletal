#![allow(clippy::unwrap_used)]

mod support;

use std::collections::BTreeMap;

use gimli::LineEncoding;
use locate::{Place, Span, Trace, hot};
use rewrite::{Changes, Position, trace_back};
use support::{Function, Spot, Written, write};

const MAIN: usize = 0;
const LIBRARY: usize = 2;

const ONE_LOCAL: [u8; 3] = [1, 1, 0x7F];
const ADD: [u8; 6] = [0x41, 1, 0x41, 2, 0x6A, 0x1A];
const DIVIDE: [u8; 6] = [0x41, 1, 0x41, 2, 0x6D, 0x1A];
const CALL_THE_LIBRARY: [u8; 2] = [0x10, 0];
const END: u8 = 0x0B;

const IN_THE_LIBRARY: u32 = 3;
const IN_MAIN: u32 = IN_THE_LIBRARY + 6 + 1 + 1 + 3;
const DIVISION: u32 = IN_MAIN + 6;
const CALL: u32 = DIVISION + 6;

fn program() -> Written {
    let library = [&[0][..], &ADD, &[END]].concat();
    let main = [&ONE_LOCAL[..], &ADD, &DIVIDE, &CALL_THE_LIBRARY, &[END]].concat();
    let at = |file, line| Spot { file, line };
    let functions = [
        Function {
            range: IN_THE_LIBRARY - 1..IN_THE_LIBRARY + 7,
            rows: vec![(IN_THE_LIBRARY - 1, at(LIBRARY, 700))],
            calls: vec![],
        },
        Function {
            range: IN_MAIN - 3..CALL + 3,
            rows: vec![(IN_MAIN - 3, at(MAIN, 10)), (DIVISION, at(MAIN, 11)), (CALL, at(MAIN, 12))],
            calls: vec![],
        },
    ];
    write(&[library, main], &functions, LineEncoding::default(), &mut |_| 0)
}

const SAMPLED: Changes = Changes { is_sampled: true, is_deep: false };

fn seen_in_the_copy(program: &Written, wanted: u32) -> u32 {
    let positions: Vec<_> = (0..500).map(Position::Byte).collect();
    let origins = trace_back(&program.module, SAMPLED, &positions).unwrap();
    u32::try_from(origins.iter().rposition(|&origin| origin == Some(wanted)).unwrap()).unwrap()
}

fn at(calls: &[u32]) -> Trace {
    let engine = "at http://localhost/runner.wasm:wasm-function[508]:0x55fd8";
    let calls = calls.iter().map(|at| format!("at wasm://wasm/1a23c6f2:wasm-function[1]:{at:#x}"));
    Trace::below_the_engine(&std::iter::once(engine.into()).chain(calls).collect::<Vec<_>>().join("\n"))
}

fn sampled(program: &Written) -> BTreeMap<Trace, f64> {
    let [library, main, call] = [IN_THE_LIBRARY, IN_MAIN, CALL].map(|at| seen_in_the_copy(program, at));
    [(at(&[main, call]), 17.0), (at(&[library, call]), 5.0), (at(&[library, call, main]), 3.0)].into()
}

const fn exactly(line: u32) -> Place<&'static str> {
    Place { file: None, line, exact: true }
}

#[test]
fn a_block_shares_its_time_by_cost_and_the_library_leaves_it_to_its_caller() {
    let program = program();
    let named = |sampled| hot(&program.module, SAMPLED, &sampled, |name| name == "main.cpp");
    assert_eq!(named(sampled(&program)), [Span { place: exactly(11), to: 12 }]);
    let [library, main, call] = [IN_THE_LIBRARY, IN_MAIN, CALL].map(|at| seen_in_the_copy(&program, at));
    let mostly = |ms_in_the_library| named([(at(&[main]), 17.0), (at(&[library, call]), ms_in_the_library)].into());
    assert_eq!(mostly(51.0), [Span { place: exactly(11), to: 12 }]);
    assert_eq!(mostly(51.1), [Span { place: exactly(12), to: 12 }]);
}

#[test]
fn time_that_no_line_of_ours_explains_counts_as_well() {
    let program = program();
    let named = |ms| {
        let mut sampled = sampled(&program);
        sampled.insert(at(&[seen_in_the_copy(&program, IN_THE_LIBRARY)]), ms);
        hot(&program.module, SAMPLED, &sampled, |name| name == "main.cpp").len()
    };
    assert_eq!((named(21.0), named(21.1)), (1, 0));
}

#[test]
fn safari_says_only_in_which_function() {
    let program = program();
    let spans = |calls: &[u32]| {
        let engine_and_calls = std::iter::once(&1).chain(calls).map(|call| format!("{call}@wasm-function[{call}]\n"));
        let stack = format!("trace@http://localhost/runner.js:9:1\n{}", engine_and_calls.collect::<String>());
        hot(&program.module, SAMPLED, &[(Trace::below_the_engine(&stack), 4.0)].into(), |name| name == "main.cpp")
            .iter()
            .map(|span| (span.place.line, span.place.exact, span.to))
            .collect::<Vec<_>>()
    };
    assert_eq!(spans(&[1]), [(10, false, 10)]);
    assert_eq!(spans(&[0, 1]), [(10, false, 10)]);
    assert_eq!(spans(&[0]), []);
}

#[test]
fn a_program_that_never_recurses_is_no_other_when_it_should_go_deeper() {
    let program = program();
    let deep = Changes { is_deep: true, ..SAMPLED };
    let spans = hot(&program.module, deep, &sampled(&program), |name| name == "main.cpp");
    assert_eq!(spans, [Span { place: exactly(11), to: 12 }]);
}

#[test]
fn nothing_is_said_without_samples_or_debug_information() {
    let program = program();
    assert_eq!(hot(&program.module, SAMPLED, &BTreeMap::new(), |_| true), []);
    assert_eq!(hot(&[1, 2, 3], SAMPLED, &sampled(&program), |_| true), []);
}
