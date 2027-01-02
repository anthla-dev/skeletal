use rewrite::{Malformed, OVERFLOW_FLAG, UNMAPPED, protect};
use wasmi::Val;

use crate::support::{Ran, compile, is_valid, number, wat};

const DEEP: &str = r#"
(module
  (memory 2)
  (global $pointer (mut i32) (i32.const 69632))
  (func $leaf (param $value i32) (result i32)
    (i32.store (i32.sub (global.get $pointer) (i32.const 128)) (local.get $value))
    (i32.load (i32.sub (global.get $pointer) (i32.const 128))))
  (func $deep (export "deep") (param $left i32) (result i32)
    (local $frame i32)
    (global.set $pointer (local.tee $frame (i32.sub (global.get $pointer) (i32.const 64))))
    (i32.store (local.get $frame) (call $leaf (local.get $left)))
    (if (i32.eqz (local.get $left)) (then
      (global.set $pointer (i32.add (local.get $frame) (i32.const 64)))
      (return (i32.const 1))))
    (i32.add (call $deep (i32.sub (local.get $left) (i32.const 1))) (i32.const 1))
    (global.set $pointer (i32.add (local.get $frame) (i32.const 64)))))
"#;

fn overflowed(ran: &Ran) -> bool {
    ran.globals.iter().any(|(name, value)| name == OVERFLOW_FLAG && value == "I32(1)")
}

fn has_a_null_page(module: &[u8]) -> bool {
    module.windows(UNMAPPED.len()).any(|name| name == UNMAPPED.as_bytes())
}

fn overflows_right_after(module: &[u8], calls: i32) {
    is_valid(module).unwrap();
    let module = compile(module);
    let fits = module.call("deep", &[Val::I32(calls - 1)]);
    assert_eq!((number(&fits), overflowed(&fits)), (calls, false));
    let over = module.call("deep", &[Val::I32(calls)]);
    assert!(overflowed(&over));
    assert!(over.outcome.unwrap_err().contains("unreachable"));
}

#[test]
fn an_overflow_becomes_a_trap_with_a_flag_and_other_runs_stay_the_same() {
    let protected = protect(&wat(DEEP)).unwrap();
    assert!(has_a_null_page(&protected));
    overflows_right_after(&protected, (4096 - 128) / 64);
    let unprotected = compile(&wat(DEEP)).call("deep", &[Val::I32(1100)]);
    assert!(unprotected.outcome.unwrap_err().contains("out of bounds"));
}

#[test]
fn the_stack_ends_where_the_program_says_it_does() {
    let floor = r#"(global $low i32 (i32.const 67584)) (export "__stack_low" (global $low))"#;
    let protected = protect(&wat(&DEEP.replace("(func $leaf", &format!("{floor} (func $leaf")))).unwrap();
    overflows_right_after(&protected, (2048 - 128) / 64);
}

#[test]
fn a_module_that_uses_memory_in_an_unusual_way_only_gets_the_check() {
    let sections = [
        r#"(data (i32.const 65535) "too low")"#,
        r#"(data "copied later")"#,
        "(memory 1)",
        r#"(data (i32.const 65536) "") (func (memory.init 0 (i32.const 0) (i32.const 0) (i32.const 0)))"#,
    ];
    let vectors = [
        "(drop (v128.load (i32.const 0)))",
        "(v128.store (i32.const 0) (v128.const i32x4 1 2 3 4))",
        "(drop (v128.load8_lane 3 (i32.const 0) (v128.const i64x2 0 0)))",
        "(v128.store64_lane 1 (i32.const 0) (v128.const i64x2 0 0))",
        "(drop (v128.load64_zero (i32.const 0)))",
    ];
    let vectors = vectors.map(|vector| format!("(func {vector})"));
    for unusual in sections.into_iter().chain(vectors.iter().map(String::as_str)) {
        let protected = protect(&wat(&DEEP.replace("(memory 2)", &format!("(memory 2) {unusual}")))).unwrap();
        assert!(!has_a_null_page(&protected), "{unusual}");
        overflows_right_after(&protected, (69_632 - 128) / 64);
    }
}

#[test]
fn vectors_that_stay_out_of_memory_are_no_problem() {
    let shuffled = "(func (drop (i8x16.shuffle 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 (v128.const i64x2 1 2) (v128.const i64x2 3 4))))";
    let protected = protect(&wat(&DEEP.replace("(memory 2)", &format!("(memory 2) {shuffled}")))).unwrap();
    assert!(has_a_null_page(&protected));
    overflows_right_after(&protected, (4096 - 128) / 64);
}

#[test]
fn a_module_it_cannot_protect_is_refused_with_the_reason() {
    assert_eq!(protect(&[1, 2, 3]), Err(Malformed::NotAModule));
    assert_eq!(protect(b"\0asm\x01\0\0\0\x01\x05"), Err(Malformed::EndsEarly));
    for (module, reason) in [
        ("(module)", "module without this section"),
        (r#"(module (global i32 (i32.const 1)) (func (export "f")))"#, "first global"),
        (
            r#"(module (global (mut i32) (i32.const 1)) (func (export "f")))"#,
            "module that never moves its stack pointer",
        ),
    ] {
        assert_eq!(protect(&wat(module)), Err(Malformed::Unsupported(reason)));
    }
}
