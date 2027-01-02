use rewrite::{Malformed, STACK_BYTES, deepen};
use wasmi::Val;

use crate::support::{Compiled, compile, is_valid, number, wat};

const SMALL_STACK: u32 = 4000;

fn deeper(text: &str) -> Vec<u8> {
    let deep = deepen(&wat(text), SMALL_STACK).unwrap().unwrap();
    is_valid(&deep).unwrap();
    deep
}

fn plain_and_deep(text: &str) -> (Compiled, Compiled) {
    (compile(&wat(text)), compile(&deeper(text)))
}

const RECURSION: &str = r#"
(module
  (type $unary (func (param i32) (result i32)))
  (import "host" "unused" (func $unused))
  (table 4 funcref)
  (elem (i32.const 1) $down $other)
  (global $total (export "total") (mut i32) (i32.const 0))
  (func $sum (export "sum") (param i32) (result i32)
    (if (result i32) (local.get 0)
      (then (i32.add (call $sum (i32.sub (local.get 0) (i32.const 1))) (local.get 0)))
      (else (i32.const 0))))
  (func $even (export "even") (param i32) (result i32)
    (if (result i32) (local.get 0) (then (call $odd (i32.sub (local.get 0) (i32.const 1)))) (else (i32.const 1))))
  (func $odd (param i32) (result i32)
    (if (result i32) (local.get 0) (then (return_call $even (i32.sub (local.get 0) (i32.const 1)))) (else (i32.const 0))))
  (func $down (export "down") (param i32) (result i32)
    (if (result i32) (local.get 0)
      (then (i32.add (i32.const 1) (call_indirect (type $unary) (i32.sub (local.get 0) (i32.const 1)) (i32.const 1))))
      (else (i32.const 0))))
  (func $other (param i32) (result i32) (local.get 0))
  (func $many (export "many") (param $a i64) (param $b f32) (param $c f64) (param $n i32) (result f64)
    (if (result f64) (local.get $n)
      (then (f64.add (local.get $c)
        (call $many (i64.add (local.get $a) (i64.const 1)) (f32.mul (local.get $b) (f32.const 0.5)) (local.get $c) (i32.sub (local.get $n) (i32.const 1)))))
      (else (f64.convert_i64_s (local.get $a)))))
  (func $silent (export "silent") (param i32)
    (global.set $total (i32.add (global.get $total) (i32.const 1)))
    (if (local.get 0) (then (call $silent (i32.sub (local.get 0) (i32.const 1))))))
  (func $flat (export "flat") (param i32) (result i32) (call $sum (local.get 0))))
"#;

fn recursion() -> String {
    RECURSION.replace(r#"(import "host" "unused" (func $unused))"#, "")
}

#[test]
fn every_kind_of_recursion_gives_the_same_when_it_goes_on_in_other_stacks() {
    let (plain, deep) = plain_and_deep(&recursion());
    for name in ["sum", "even", "down", "flat"] {
        let given = [Val::I32(500)];
        let (few, many) = (plain.call(name, &given), deep.call(name, &given));
        assert_eq!(number(&few), number(&many), "{name}");
        assert_eq!(few.hops, 0);
        assert!(many.hops > 20, "{name} made {} hops", many.hops);
    }
    let given = [Val::I64(-4), Val::F32(1.5.into()), Val::F64(0.25.into()), Val::I32(300)];
    assert_eq!(format!("{:?}", plain.call("many", &given).outcome), format!("{:?}", deep.call("many", &given).outcome));
    let silent = deep.call("silent", &[Val::I32(400)]);
    assert_eq!(silent.outcome.unwrap().len(), 0);
    assert_eq!(silent.globals, [("total".into(), "I32(401)".into())]);
}

#[test]
fn the_count_goes_back_down_so_a_second_time_is_no_deeper_than_the_first() {
    let mut program = compile(&deeper(&recursion())).start().unwrap();
    let sum = program.instance.get_typed_func::<i32, i32>(&program.store, "sum").unwrap();
    let mut hops = Vec::new();
    for _ in 0..3 {
        *program.store.data_mut() = 0;
        assert_eq!(sum.call(&mut program.store, 100).unwrap(), 5050);
        hops.push(*program.store.data());
    }
    assert_eq!(hops[1], hops[2]);
    assert!(hops[0] > 0 && hops[1].abs_diff(hops[0]) <= 1, "{hops:?}");
}

#[test]
fn a_shallow_run_stays_on_its_own_stack() {
    let deep = compile(&deepen(&wat(&recursion()), STACK_BYTES).unwrap().unwrap());
    let ran = deep.call("sum", &[Val::I32(1000)]);
    assert_eq!((number(&ran), ran.hops), (500_500, 0));
}

#[test]
fn imports_the_start_function_references_and_names_keep_their_meaning() {
    let text = r#"
    (module
      (type $unary (func (param i32) (result i32)))
      (global $started (export "started") (mut i32) (i32.const 0))
      (table $t 2 funcref)
      (elem (i32.const 0) $leaf)
      (start $begin)
      (func $begin (global.set $started (call $loop (i32.const 100))))
      (func $leaf (param i32) (result i32) (i32.mul (local.get 0) (i32.const 3)))
      (func $loop (param i32) (result i32)
        (if (result i32) (local.get 0) (then (i32.add (i32.const 2) (call $loop (i32.sub (local.get 0) (i32.const 1))))) (else (i32.const 5))))
      (func (export "through") (param i32) (result i32) (call_indirect (type $unary) (local.get 0) (i32.const 0)))
      (func (export "taken") (result i32)
        (table.set $t (i32.const 1) (ref.func $leaf))
        (call_indirect (type $unary) (i32.const 7) (i32.const 1))))"#;
    let deep = compile(&deeper(text));
    let through = deep.call("through", &[Val::I32(4)]);
    assert_eq!(number(&through), 12);
    assert_eq!(through.globals, [("started".into(), "I32(205)".into())]);
    assert_eq!(number(&deep.call("taken", &[])), 21);
}

#[test]
fn a_recursive_function_can_be_referenced_from_code_and_from_a_global() {
    let text = r#"
    (module
      (type $unary (func (param i32) (result i32)))
      (table $t 1 funcref)
      (global $kept funcref (ref.func $sum))
      (func $first (result i32) (i32.const -1))
      (func $sum (export "sum") (param i32) (result i32)
        (if (result i32) (local.get 0) (then (i32.add (local.get 0) (call $sum (i32.sub (local.get 0) (i32.const 1))))) (else (i32.const 0))))
      (func (export "by code") (result i32)
        (table.set $t (i32.const 0) (ref.func $sum))
        (call_indirect (type $unary) (i32.const 500) (i32.const 0)))
      (func (export "by global") (result i32)
        (table.set $t (i32.const 0) (global.get $kept))
        (call_indirect (type $unary) (i32.const 500) (i32.const 0))))"#;
    let (plain, deep) = plain_and_deep(text);
    for name in ["by code", "by global"] {
        let ran = deep.call(name, &[]);
        assert_eq!((number(&ran), number(&plain.call(name, &[]))), (125_250, 125_250));
        assert!(ran.hops > 20);
    }
}

#[test]
fn a_function_that_catches_notes_the_count_and_puts_it_back() {
    let text = r#"
    (module
      (tag $thrown (param i32))
      (global (mut i32) (i32.const 0))
      (func $descend (param $n i32) (result i32)
        (local $spare f64) (local $kept i32)
        (block $caught (result i32)
          (block $all
            (try_table (result i32) (catch $thrown $caught) (catch_all $all)
              (if (i32.eqz (local.get $n)) (then (throw $thrown (i32.const 9))))
              (call $descend (i32.sub (local.get $n) (i32.const 1))))
            (return))
          (i32.const 3))
        (local.set $kept)
        (local.get $kept))
      (func (export "run") (result i32) (call $descend (i32.const 10))))"#;
    let deep = deeper(text);
    let shown = format!(
        "{:?}",
        wasmparser::Parser::new(0)
            .parse_all(&deep)
            .filter_map(|part| match part.unwrap() {
                wasmparser::Payload::CodeSectionEntry(body) =>
                    Some(body.get_locals_reader().unwrap().into_iter().map(Result::unwrap).collect::<Vec<_>>()),
                _ => None,
            })
            .collect::<Vec<_>>()
    );
    assert_eq!(shown, "[[(1, F64), (1, I32), (1, I32)], [], [(1, I32)]]");
}

#[test]
fn nothing_changes_when_no_function_can_call_itself() {
    let straight = r#"(module (memory 1) (global (mut i32) (i32.const 0)) (func $a) (func (export "b") (call $a)))"#;
    assert_eq!(deepen(&wat(straight), SMALL_STACK), Ok(None));
    assert_eq!(deepen(&[1, 2, 3], SMALL_STACK), Err(Malformed::NotAModule));
    assert!(deepen(b"\0asm\x01\0\0\0", SMALL_STACK).is_err());
}
