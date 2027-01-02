use rewrite::{FUEL, Malformed, SAMPLER, block_from, deepen, sample};
use wasmi::{Func, Ref, Val};

use crate::support::{Program, compile, is_valid, wat};

const PROGRAM: &str = r#"
(module
  (import "deep" "away" (func $away))
  (memory 1)
  (global $out (mut i32) (i32.const 0))
  (func $leaves (export "leaves") (param $how i32)
    (block $two
      (block $one
        (block $zero
          (br_table $zero $one $two 3 (local.get $how)))
        (global.set $out (i32.const 1))
        (return))
      (global.set $out (i32.const 2))
      (br_if 1 (local.get $how)))
    (global.set $out (i32.const 3)))
  (func (export "calls") (param $how i32)
    (call $leaves (local.get $how))
    (global.set $out (i32.const 4)))
  (func (export "tail") (param $how i32)
    (return_call $leaves (local.get $how)))
  (func (export "loops") (param $times i32)
    (local $sum i32)
    (loop $again
      (call $leaves (i32.const 2))
      (local.set $sum (i32.add (local.get $sum) (i32.div_u (global.get $out) (i32.const 3))))
      (br_if $again (local.tee $times (i32.sub (local.get $times) (i32.const 1)))))
    (global.set $out (local.get $sum)))
  (func (export "fills") (param $size i32)
    (memory.fill (i32.const 0) (i32.const 7) (local.get $size))
    (memory.copy (i32.const 8) (i32.const 0) (local.get $size))
    (global.set $out (i32.load8_u (i32.const 9))))
  (func (export "floats") (param $given i32)
    (global.set $out (i32.trunc_f64_s
      (f64.sqrt (f64.div (f64.add (f64.convert_i32_s (local.get $given)) (f64.const 1)) (f64.const 2))))))
  (func (export "away"))
  (func (export "asks") (param i32)
    (call $away)
    (global.set $out (local.get 0)))
  (export "out" (global $out)))
"#;

fn fuel(program: &mut Program) -> i32 {
    program.instance.get_global(&program.store, FUEL).unwrap().get(&program.store).i32().unwrap()
}

fn run(program: &mut Program, name: &str, given: i32) -> i32 {
    let function = program.instance.get_func(&program.store, name).unwrap();
    function.call(&mut program.store, &[Val::I32(given)], &mut []).unwrap();
    program.instance.get_global(&program.store, "out").unwrap().get(&program.store).i32().unwrap()
}

fn spent<const COUNT: usize>(name: &str, given: [i32; COUNT]) -> [i32; COUNT] {
    let sampled = compile(&sample(&wat(PROGRAM)).unwrap());
    given.map(|given| {
        let mut program = sampled.start().unwrap();
        run(&mut program, name, given);
        i32::MAX - fuel(&mut program)
    })
}

#[test]
fn every_way_out_of_a_function_pays_for_what_ran() {
    is_valid(&sample(&wat(PROGRAM)).unwrap()).unwrap();
    let costs = [1 + 2, 1 + 2, 1 + 1, 1];
    assert_eq!(spent("leaves", [0, 1, 2, 3]), costs);
    assert_eq!(spent("calls", [0, 1, 2, 3]), costs.map(|cost| 4 + cost + 1));
    assert_eq!(spent("tail", [0, 1, 2, 3]), costs.map(|cost| 4 + cost));
}

#[test]
fn one_instruction_pays_for_all_the_memory_it_goes_through_and_for_a_call_outside() {
    assert_eq!(spent("fills", [0, 15, 16, 1600]), [0, 0, 1, 100].map(|steps| 2 * steps + 2));
    assert_eq!(spent("asks", [5]), [1000 + 1]);
}

#[test]
fn decimal_numbers_pay_more_than_whole_ones() {
    assert_eq!(spent("floats", [7]), [1 + 3 + 16 + 16 + 1 + 1]);
}

#[test]
fn the_sampler_is_called_once_the_fuel_is_gone_and_the_program_does_not_notice() {
    const EVERY: i32 = 1000;
    let linked = wat(PROGRAM);
    let mut program = compile(&sample(&linked).unwrap()).start().unwrap();
    let left = program.instance.get_global(&program.store, FUEL).unwrap();
    let refill = Func::wrap(&mut program.store, move |mut caller: wasmi::Caller<'_, u32>| {
        *caller.data_mut() += 1;
        let given = left.get(&caller).i32().unwrap() + EVERY;
        left.set(&mut caller, Val::I32(given)).unwrap();
    });
    let table = program.instance.get_table(&program.store, SAMPLER).unwrap();
    table.set(&mut program.store, 0, Ref::Func(refill.into())).unwrap();
    left.set(&mut program.store, Val::I32(EVERY)).unwrap();

    let times = 5000;
    assert_eq!(run(&mut program, "loops", times), run(&mut compile(&linked).start().unwrap(), "loops", times));
    let samples = i32::try_from(*program.store.data()).unwrap();
    let once = 4 + (1 + 1) + (1 + 10 + 1) + (1 + 1);
    assert_eq!(samples * EVERY + EVERY - fuel(&mut program), once * times + 1);
}

#[test]
fn the_sampler_does_not_make_a_program_look_recursive() {
    let linked = wat(r"(module (type $plain (func)) (table 1 funcref) (elem (i32.const 0) $handler)
        (func $handler (call $next)) (func $next) (func (call_indirect (type $plain) (i32.const 0))))");
    assert_eq!(deepen(&linked, 1000), Ok(None));
    assert_eq!(deepen(&sample(&linked).unwrap(), 1000), Ok(None));
}

#[test]
fn a_block_ends_where_the_program_may_go_somewhere_else() {
    let module =
        wat("(module (func (local i64) i32.const 1 i32.const 2 i32.rem_s drop block nop i32.const 3 br_if 0 end))");
    let first = 5;
    let costs = [(0, 0), (2, 0), (4, 10), (5, 1), (6, 0), (8, 0), (9, 0), (11, 1)];
    assert_eq!(block_from(&module, first), Ok(costs.map(|(at, cost)| (first + at, cost)).to_vec()));
    let module =
        wat("(module (memory 1) (func i32.const 1 drop i32.const 0 i32.const 0 i32.const 9 memory.copy nop return))");
    let first = 3;
    assert_eq!(
        block_from(&module, first),
        Ok([(0, 0), (2, 1), (3, 0), (5, 0), (7, 0)].map(|(at, cost)| (first + at, cost)).to_vec())
    );
    assert_eq!(block_from(&module, first + 9), Ok(vec![(first + 9, 1)]));
    assert_eq!(block_from(&module, first + 13), Ok(vec![(first + 13, 0), (first + 14, 1)]));
    assert_eq!(block_from(&module, 0), Ok(Vec::new()));
    assert_eq!(block_from(&module, 99), Ok(Vec::new()));
    assert_eq!(block_from(&[], first), Err(Malformed::NotAModule));
}
