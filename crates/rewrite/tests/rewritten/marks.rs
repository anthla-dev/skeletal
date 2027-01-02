use std::fmt::Write;

use rewrite::{MARKS, mark};
use wasmi::Val;

use crate::support::{compile, is_valid, wat};

#[test]
fn every_function_that_ran_leaves_a_mark() {
    let mut text = String::from("(module (global i32 (i32.const 5))");
    for number in 0..70 {
        let called = [(0, 31), (31, 69), (40, 40)].iter().find(|&&(caller, _)| caller == number);
        let called = called.map_or(String::new(), |(_, called)| {
            format!("(if (local.get 0) (then (call {called} (i32.sub (local.get 0) (i32.const 1)))))")
        });
        write!(text, r#"(func (export "{number}") (param i32) {called})"#).unwrap();
    }
    let marked = mark(&wat(&(text + ")"))).unwrap();
    is_valid(&marked).unwrap();
    let marked = compile(&marked);
    let marks = |name: &str, given: i32| {
        let ran = marked.call(name, &[Val::I32(given)]);
        ran.outcome.unwrap();
        (0..3)
            .map(|group| {
                let name = format!("{MARKS} {group}");
                let (_, value) = ran.globals.iter().find(|(known, _)| *known == name).unwrap();
                value.trim_start_matches("I32(").trim_end_matches(')').parse::<i32>().unwrap().cast_unsigned()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(marks("0", 0), [1, 0, 0]);
    assert_eq!(marks("0", 1), [1 | 1 << 31, 0, 0]);
    assert_eq!(marks("0", 5), [1 | 1 << 31, 0, 1 << 5]);
    assert_eq!(marks("40", 3), [0, 1 << 8, 0]);
}
