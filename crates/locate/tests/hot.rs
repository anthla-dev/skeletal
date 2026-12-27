#![allow(clippy::unwrap_used)]

mod support;

use gimli::LineEncoding;
use locate::{Moment, Place, Span, hot};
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

fn seen_in_the_copy(program: &Written, wanted: u32) -> u32 {
    let made = Changes { is_sampled: true, is_deep: false };
    let positions: Vec<_> = (0..500).map(Position::Byte).collect();
    let origins = trace_back(&program.module, made, &positions).unwrap();
    u32::try_from(origins.iter().rposition(|&origin| origin == Some(wanted)).unwrap()).unwrap()
}

fn chrome(calls: &[u32]) -> String {
    let engine = "at http://localhost/engine.wasm:wasm-function[508]:0x55fd8";
    let calls = calls.iter().map(|at| format!("at wasm://wasm/1a23c6f2:wasm-function[1]:{at:#x}"));
    std::iter::once(engine.into()).chain(calls).collect::<Vec<_>>().join("\n")
}

fn moments(program: &Written) -> Vec<Moment> {
    let [library, main, call] = [IN_THE_LIBRARY, IN_MAIN, CALL].map(|at| seen_in_the_copy(program, at));
    vec![
        Moment { ms: 17.0, stack: chrome(&[main, call]) },
        Moment { ms: 5.0, stack: chrome(&[library, call]) },
        Moment { ms: 3.0, stack: chrome(&[library, call, main]) },
    ]
}

const fn exactly(line: u32) -> Place<'static> {
    Place { file: None, line, exact: true }
}

#[test]
fn a_block_shares_its_time_by_cost_and_the_library_leaves_it_to_its_caller() {
    let program = program();
    let spans = hot(&program.module, false, &moments(&program), |name| name == "main.cpp");
    assert_eq!(spans, [Span { place: exactly(11), to: 12 }]);
    let [library, main, call] = [IN_THE_LIBRARY, IN_MAIN, CALL].map(|at| seen_in_the_copy(&program, at));
    let mostly = |ms_in_the_library| {
        let library = Moment { ms: ms_in_the_library, stack: chrome(&[library, call]) };
        let moments = [Moment { ms: 17.0, stack: chrome(&[main]) }, library];
        hot(&program.module, false, &moments, |name| name == "main.cpp")
    };
    assert_eq!(mostly(51.0), [Span { place: exactly(11), to: 12 }]);
    assert_eq!(mostly(51.1), [Span { place: exactly(12), to: 12 }]);
}

#[test]
fn time_that_no_line_of_ours_explains_counts_as_well() {
    let program = program();
    let named = |ms| {
        let lost = Moment { ms, stack: chrome(&[seen_in_the_copy(&program, IN_THE_LIBRARY)]) };
        let moments: Vec<_> = moments(&program).into_iter().chain([lost]).collect();
        hot(&program.module, false, &moments, |name| name == "main.cpp").len()
    };
    assert_eq!((named(21.0), named(21.1)), (1, 0));
}

#[test]
fn safari_says_only_in_which_function() {
    let program = program();
    let spans = |calls: &[u32]| {
        let engine_and_calls = std::iter::once(&1).chain(calls).map(|call| format!("{call}@wasm-function[{call}]\n"));
        let stack = format!("note@http://localhost/sampling.ts:9:1\n{}", engine_and_calls.collect::<String>());
        hot(&program.module, false, &[Moment { ms: 4.0, stack }], |name| name == "main.cpp")
            .iter()
            .map(|span| (span.place.line, span.place.exact, span.to))
            .collect::<Vec<_>>()
    };
    assert_eq!(spans(&[1]), [(10, false, 10)]);
    assert_eq!(spans(&[0, 1]), [(10, false, 10)]);
    assert_eq!(spans(&[0]), []);
}

#[test]
fn nothing_is_said_without_samples_or_debug_information() {
    let program = program();
    assert_eq!(hot(&program.module, false, &[], |_| true), []);
    assert_eq!(hot(&[1, 2, 3], false, &moments(&program), |_| true), []);
    assert_eq!(hot(&program.module, true, &moments(&program), |_| true), []);
}
