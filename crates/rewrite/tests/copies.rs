#![allow(clippy::unwrap_used)]

mod support;

use rewrite::{Changes, FUEL, OVERFLOW_FLAG, copy};
use support::{call, is_valid, number, start, wat};
use wasmi::Val;

const HOP: &str = "hop 0";

const PROGRAM: &str = r#"
(module
  (global $stack (mut i32) (i32.const 90000))
  (memory (export "memory") 2)
  (func $sum (export "sum") (param i32) (result i32)
    (global.set $stack (i32.sub (global.get $stack) (i32.const 16)))
    (if (result i32) (local.get 0)
      (then (i32.add (call $sum (i32.sub (local.get 0) (i32.const 1))) (local.get 0)))
      (else (i32.const 0)))
    (global.set $stack (i32.add (global.get $stack) (i32.const 16)))))
"#;

const COMBINATIONS: [Changes; 4] = [
    Changes { is_sampled: false, is_deep: false },
    Changes { is_sampled: false, is_deep: true },
    Changes { is_sampled: true, is_deep: false },
    Changes { is_sampled: true, is_deep: true },
];

fn names(module: &[u8]) -> Vec<String> {
    let engine = wasmi::Engine::default();
    wasmi::Module::new(&engine, module).unwrap().exports().map(|export| export.name().into()).collect()
}

#[test]
fn a_copy_has_the_changes_that_were_asked_for_and_still_does_the_same() {
    let program = wat(PROGRAM);
    for wanted in COMBINATIONS {
        let copied = copy(&program, wanted);
        assert_eq!(is_valid(&copied), Ok(()));
        let has = |name| names(&copied).iter().any(|known| known == name);
        assert_eq!((has(OVERFLOW_FLAG), has(FUEL), has(HOP)), (true, wanted.is_sampled, wanted.is_deep), "{wanted:?}");
        assert_eq!(number(&call(&copied, "sum", &[Val::I32(100)])), 5050, "{wanted:?}");
    }
}

#[test]
fn the_page_that_the_worker_takes_early_comes_on_top_of_what_the_program_may_use() {
    let pages = |memory: &str| {
        let program = wat(&PROGRAM.replace(r#"(memory (export "memory") 2)"#, memory));
        [false, true].map(|is_deep| {
            let ran = start(&copy(&program, Changes { is_sampled: false, is_deep })).unwrap();
            let memory = ran.instance.get_memory(&ran.store, "memory").unwrap().ty(&ran.store);
            (memory.minimum(), memory.maximum())
        })
    };
    let without_an_empty_page = r#"(memory (export "memory") 2 65536) (data (i32.const 8) "low")"#;
    assert_eq!(pages(r#"(memory (export "memory") 2 40)"#), [(1, Some(39)), (1, Some(40))]);
    assert_eq!(pages(r#"(memory (export "memory") 2)"#), [(1, None), (1, None)]);
    assert_eq!(pages(without_an_empty_page), [(2, Some(65536)), (2, Some(65536))]);
}

#[test]
fn a_change_that_cannot_be_made_is_left_out() {
    let flat = wat(r#"(module (func (export "one") (result i32) (i32.const 1)))"#);
    let deep = Changes { is_sampled: false, is_deep: true };
    assert_eq!(copy(&flat, deep), flat);
    for wanted in COMBINATIONS {
        assert_eq!(copy(&[1, 2, 3], wanted), [1, 2, 3]);
    }
}
