use rewrite::{Malformed, Parts, function_sizes, split};
use wasmi::Val;

use crate::support::{MISSING, Program, attach_to, compile, is_valid, wat};

const PROGRAM: &str = r#"
(module
  (type $unary (func (param i32) (result i32)))
  (import "host" "twice" (func $twice (type $unary)))
  (memory (export "memory") 1)
  (data (i32.const 8) "words of the program")
  (global $calls (export "calls") (mut i32) (i32.const 0))
  (table 3 3 funcref)
  (elem (i32.const 1) $helper $seldom)
  (func $stays (export "stays") (type $unary) (call $helper (local.get 0)))
  (func $helper (type $unary)
    (global.set $calls (i32.add (global.get $calls) (i32.const 1)))
    (i32.add (call $twice (local.get 0)) (i32.const 1)))
  (func $crosses (export "crosses") (type $unary) (call $seldom (i32.add (local.get 0) (i32.const 1))))
  (func $seldom (type $unary)
    (i32.store offset=100 (local.get 0) (call $helper (call $deep (local.get 0))))
    (i32.load8_u offset=100 (local.get 0)))
  (func $deep (type $unary) (i32.add (call $twice (local.get 0)) (i32.load8_u (i32.const 8))))
  (func $through (export "through") (type $unary) (call_indirect (type $unary) (i32.const 7) (local.get 0)))
  (func $outside (export "outside") (type $unary) (call $stays (call $through (local.get 0)))))
"#;

const FUNCTIONS: usize = 7;
const OFTEN: [bool; FUNCTIONS] = [true, true, true, false, false, true, false];

fn parts(often: &[bool]) -> Parts {
    let parts = split(&wat(PROGRAM), often).unwrap();
    for part in [&parts.main, &parts.data, &parts.rest] {
        is_valid(part).unwrap();
    }
    parts
}

fn attached(program: &Program) -> u32 {
    *program.store.data()
}

#[test]
fn a_program_does_the_same_however_its_functions_are_shared_out() {
    let whole = compile(&wat(PROGRAM));
    for shared_out in 0..1 << FUNCTIONS {
        let often: Vec<_> = (0..FUNCTIONS).map(|at| shared_out >> at & 1 == 1).collect();
        let (mut before, mut after) = (whole.start().unwrap(), attach_to(&parts(&often), 1).unwrap());
        for name in ["crosses", "through", "stays", "outside", "crosses"] {
            for given in 0..4 {
                let [was, is] = [&mut before, &mut after].map(|program| program.call(name, &[Val::I32(given)]));
                assert_eq!(format!("{was:?}"), format!("{is:?}"), "{name} {given} {often:?}");
            }
        }
        assert_eq!(before.memory(), after.memory());
        assert_eq!(attached(&after), u32::from(often.contains(&false)), "{often:?}");
    }
}

#[test]
fn the_rest_is_attached_when_it_is_needed_and_only_once() {
    let mut program = attach_to(&parts(&OFTEN), 1).unwrap();
    let mut call = |name: &str, given: i32| {
        program.call(name, &[Val::I32(given)]).unwrap();
        attached(&program)
    };
    assert_eq!([call("stays", 1), call("through", 1)], [0, 0]);
    assert_eq!([call("through", 2), call("crosses", 1), call("outside", 2)], [1, 1, 1]);
}

#[test]
fn a_rest_that_is_missing_can_be_attached_later() {
    let mut program = attach_to(&parts(&OFTEN), 3).unwrap();
    for _ in 0..2 {
        assert!(program.call("crosses", &[Val::I32(1)]).unwrap_err().contains(MISSING));
    }
    assert!(program.call("stays", &[Val::I32(1)]).is_ok());
    assert!(program.call("crosses", &[Val::I32(1)]).is_ok());
    assert_eq!(attached(&program), 3);
}

#[test]
fn every_part_holds_only_what_belongs_to_it() {
    let holds = |part: &[u8], text: &str| part.windows(text.len()).any(|found| found == text.as_bytes());
    let Parts { main, data, rest } = parts(&OFTEN);
    assert_eq!([&main, &data, &rest].map(|part| holds(part, "words of the program")), [false, true, false]);
    let whole = function_sizes(&wat(PROGRAM)).unwrap();
    assert_eq!(whole.len(), FUNCTIONS);
    let stand_ins = 2;
    assert_eq!(
        function_sizes(&main).unwrap().len(),
        OFTEN.iter().filter(|is_often| **is_often).count() + stand_ins + 1
    );
    assert_eq!(function_sizes(&rest).unwrap().len(), OFTEN.iter().filter(|is_often| !**is_often).count());
}

#[test]
fn functions_nobody_named_belong_to_the_rest() {
    assert_eq!(parts(&[]), parts(&[false; FUNCTIONS]));
    assert_eq!(parts(&OFTEN[..6]), parts(&OFTEN));
}

#[test]
fn modules_that_can_not_be_split_are_refused() {
    for (text, reason) in [
        (r#"(import "a" "b" (memory 1)) (func)"#, "module that imports more than functions"),
        (r#"(import "a" "b" (global i32)) (memory 1) (func)"#, "module that imports more than functions"),
        ("(func)", "number of memories"),
        ("(memory 1) (func $start) (start $start)", "module with this section"),
        ("(memory 1) (tag) (func)", "module with this section"),
        (r#"(memory 1) (data $words "a") (func (data.drop $words))"#, "module with this section"),
        ("(memory 1) (func $tail (return_call $tail))", "tail call"),
        ("(memory 1) (table 1 funcref) (elem declare func 0) (func)", "element segment"),
        ("(memory 1) (table 1 funcref) (elem (i32.const 0) 0) (func (drop (ref.func 0)))", "reference to a function"),
        ("(memory 1) (table 1 funcref) (elem (i32.const 0) 0) (func (elem.drop 0))", "use of a segment"),
        ("(memory 1) (global funcref (ref.func 0)) (func)", "first value of a global"),
        ("(memory 1)", "module without this section"),
    ] {
        assert_eq!(split(&wat(&format!("(module {text})")), &[]), Err(Malformed::Unsupported(reason)), "{text}");
    }
    assert_eq!(split(b"text", &[]), Err(Malformed::NotAModule));
}
