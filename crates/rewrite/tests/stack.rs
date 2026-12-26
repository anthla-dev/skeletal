mod support;

use rewrite::{Malformed, OVERFLOW_FLAG, check_stack};
use support::{Ran, call, is_valid, number, wat};
use wasmi::Val;

const DEEP: &str = r#"
(module
  (memory 1)
  (global $pointer (mut i32) (i32.const 65536))
  (func $deep (export "deep") (param $left i32) (result i32)
    (local $frame i32)
    (global.set $pointer (local.tee $frame (i32.sub (global.get $pointer) (i32.const 1024))))
    (i32.store (local.get $frame) (local.get $left))
    (if (i32.eqz (local.get $left)) (then
      (global.set $pointer (i32.add (local.get $frame) (i32.const 1024)))
      (return (i32.const 1))))
    (i32.add (call $deep (i32.sub (local.get $left) (i32.const 1))) (i32.const 1))
    (global.set $pointer (i32.add (local.get $frame) (i32.const 1024)))))
"#;

fn overflowed(ran: &Ran) -> bool {
    ran.globals.iter().any(|(name, value)| name == OVERFLOW_FLAG && value == "I32(1)")
}

#[test]
fn an_overflow_becomes_a_trap_with_a_flag_and_other_runs_stay_the_same() {
    let checked = check_stack(&wat(DEEP)).unwrap();
    is_valid(&checked).unwrap();
    let fits = call(&checked, "deep", &[Val::I32(63)]);
    assert_eq!((number(&fits), overflowed(&fits)), (64, false));
    let over = call(&checked, "deep", &[Val::I32(64)]);
    assert!(over.outcome.unwrap_err().contains("unreachable"));
    assert!(overflowed(&call(&checked, "deep", &[Val::I32(64)])));
    assert!(call(&wat(DEEP), "deep", &[Val::I32(64)]).outcome.unwrap_err().contains("out of bounds"));
}

#[test]
fn the_stack_ends_where_the_program_says_it_does() {
    let floor = r#"(global $low i32 (i32.const 32768)) (export "__stack_low" (global $low))"#;
    let checked = check_stack(&wat(&DEEP.replace("(func $deep", &format!("{floor} (func $deep")))).unwrap();
    is_valid(&checked).unwrap();
    assert_eq!(number(&call(&checked, "deep", &[Val::I32(31)])), 32);
    assert!(overflowed(&call(&checked, "deep", &[Val::I32(32)])));
}

#[test]
fn vector_instructions_do_not_stop_the_check() {
    let vectors = r#"
    (func (export "vectors") (result i32)
      (global.set $pointer (i32.sub (global.get $pointer) (i32.const 16)))
      (v128.store (global.get $pointer) (v128.const i32x4 1 2 3 4))
      (i32x4.extract_lane 2
        (i8x16.shuffle 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15
          (v128.load (global.get $pointer))
          (v128.load8_lane 3 (global.get $pointer) (v128.const i64x2 0 0))))
      (global.set $pointer (i32.add (global.get $pointer) (i32.const 16))))
    (func $deep"#;
    is_valid(&check_stack(&wat(&DEEP.replace("(func $deep", vectors))).unwrap()).unwrap();
}

#[test]
fn a_module_it_cannot_check_is_refused_with_the_reason() {
    assert_eq!(check_stack(&[1, 2, 3]), Err(Malformed::NotAModule));
    assert_eq!(check_stack(b"\0asm\x01\0\0\0\x01\x05"), Err(Malformed::EndsEarly));
    for (module, reason) in [
        ("(module)", "module without this section"),
        (r#"(module (global i32 (i32.const 1)) (func (export "f")))"#, "first global"),
        (
            r#"(module (global (mut i32) (i32.const 1)) (func (export "f")))"#,
            "module that never moves its stack pointer",
        ),
    ] {
        assert_eq!(check_stack(&wat(module)), Err(Malformed::Unsupported(reason)));
    }
}
