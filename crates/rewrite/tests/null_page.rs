#![allow(clippy::unwrap_used)]

mod support;

use std::fmt::Write;

use proptest::prelude::*;
use rewrite::{UNMAPPED, protect};
use support::{Program, is_valid, start, wat};
use wasmi::Val;

const PAGE: u32 = 65_536;
const LEAST: u32 = 3;
const MOST: u32 = 6;

const LOADS: [&str; 14] = [
    "i32.load",
    "i64.load",
    "f32.load",
    "f64.load",
    "i32.load8_s",
    "i32.load8_u",
    "i32.load16_s",
    "i32.load16_u",
    "i64.load8_s",
    "i64.load8_u",
    "i64.load16_s",
    "i64.load16_u",
    "i64.load32_s",
    "i64.load32_u",
];

const STORES: [&str; 9] = [
    "i32.store",
    "i64.store",
    "f32.store",
    "f64.store",
    "i32.store8",
    "i32.store16",
    "i64.store8",
    "i64.store16",
    "i64.store32",
];

const SUMS: [&str; 4] = [
    "local.get 0 i32.const PLUS i32.add",
    "i32.const PLUS local.get 0 i32.add",
    "local.get 0 i32.const PLUS i32.const 5 drop i32.add",
    "local.get 0 i32.const PLUS i32.add i32.const 5 drop",
];

#[derive(Debug, Clone)]
enum Step {
    Load { load: &'static str, sum: &'static str, address: u32, plus: i32, offset: u32 },
    Store { store: &'static str, address: u32, offset: u32, value: u64 },
    Size,
    Grow { pages: u32 },
    Copy { to: u32, from: u32, size: u32 },
    Fill { to: u32, value: u32, size: u32 },
}

fn kind_of(instruction: &'static str) -> &'static str {
    instruction.split_once('.').unwrap().0
}

impl Step {
    fn function(&self) -> String {
        match self {
            Self::Load { load, sum, plus, offset, .. } => {
                let (kind, sum) = (kind_of(load), sum.replace("PLUS", &plus.to_string()));
                format!("(param i32) (result {kind}) {sum} {load} offset={offset}")
            }
            Self::Store { store, offset, .. } => {
                let kind = kind_of(store);
                let once = format!("local.get 0 local.get 1 {store} offset={offset}");
                format!("(param i32 {kind}) {once} {once}")
            }
            Self::Size => "(result i32) memory.size".into(),
            Self::Grow { .. } => "(param i32) (result i32) (local f32) local.get 0 memory.grow".into(),
            Self::Copy { .. } => "(param i32 i32 i32) local.get 0 local.get 1 local.get 2 memory.copy".into(),
            Self::Fill { .. } => "(param i32 i32 i32) local.get 0 local.get 1 local.get 2 memory.fill".into(),
        }
    }

    fn given(&self) -> Vec<Val> {
        let numbers = |numbers: &[u32]| numbers.iter().map(|number| Val::I32(number.cast_signed())).collect();
        match *self {
            Self::Load { address, .. } => numbers(&[address]),
            Self::Store { store, address, value, .. } => {
                let low = u32::try_from(value & u64::from(u32::MAX)).unwrap();
                let value = match kind_of(store) {
                    "i32" => Val::I32(low.cast_signed()),
                    "i64" => Val::I64(value.cast_signed()),
                    "f32" => Val::F32(f32::from_bits(low).into()),
                    _ => Val::F64(f64::from_bits(value).into()),
                };
                vec![Val::I32(address.cast_signed()), value]
            }
            Self::Size => Vec::new(),
            Self::Grow { pages } => numbers(&[pages]),
            Self::Copy { to, from, size } => numbers(&[to, from, size]),
            Self::Fill { to, value, size } => numbers(&[to, value, size]),
        }
    }

    fn touches_the_page(&self) -> bool {
        match *self {
            Self::Load { address, plus, offset, .. } => {
                u64::from(address.wrapping_add_signed(plus)) + u64::from(offset) < PAGE.into()
            }
            Self::Store { address, offset, .. } => u64::from(address) + u64::from(offset) < PAGE.into(),
            Self::Size | Self::Grow { .. } => false,
            Self::Copy { to, from, size } => size > 0 && to.min(from) < PAGE,
            Self::Fill { to, size, .. } => size > 0 && to < PAGE,
        }
    }

    fn is_empty(&self) -> bool {
        matches!(self, Self::Copy { size: 0, .. } | Self::Fill { size: 0, .. })
    }
}

fn number() -> impl Strategy<Value = u32> {
    let around = |at: u32| at - 12..at + 12;
    prop_oneof![
        0..24_u32,
        around(PAGE),
        PAGE..LEAST * PAGE,
        around(LEAST * PAGE),
        around(MOST * PAGE),
        u32::MAX - PAGE - 12..=u32::MAX - PAGE + 12,
        u32::MAX - 24..=u32::MAX,
        any::<u32>(),
    ]
}

fn step() -> impl Strategy<Value = Step> {
    let few = || prop_oneof![Just(0), 0..24_u32, 0..PAGE];
    let offset = || prop_oneof![Just(0), 0..24_u32, number()];
    let plus = prop_oneof![-24..24_i32, number().prop_map(u32::cast_signed)];
    prop_oneof![
        6 => (prop::sample::select(LOADS.as_slice()), prop::sample::select(SUMS.as_slice()), number(), plus, offset())
            .prop_map(|(load, sum, address, plus, offset)| Step::Load { load, sum, address, plus, offset }),
        6 => (prop::sample::select(STORES.as_slice()), number(), offset(), any::<u64>())
            .prop_map(|(store, address, offset, value)| Step::Store { store, address, offset, value }),
        1 => Just(Step::Size),
        1 => (0..3_u32).prop_map(|pages| Step::Grow { pages }),
        2 => (number(), number(), few()).prop_map(|(to, from, size)| Step::Copy { to, from, size }),
        2 => (number(), any::<u32>(), few()).prop_map(|(to, value, size)| Step::Fill { to, value, size }),
    ]
}

fn module(steps: &[Step]) -> Vec<u8> {
    let mut text = format!(
        r#"(module (memory (export "memory") {LEAST} {MOST}) (global $pointer (mut i32) (i32.const {}))
        (data (i32.const {PAGE}) "the first bytes there are") (data (i32.const {}) "\01\02\03\ff")
        (func (export "move") (global.set $pointer (global.get $pointer)))"#,
        LEAST * PAGE,
        LEAST * PAGE - 4,
    );
    for (number, step) in steps.iter().enumerate() {
        write!(text, "(func (export \"{number}\") {})", step.function()).unwrap();
    }
    wat(&(text + ")"))
}

fn run(program: &mut Program, name: &str, given: &[Val]) -> Result<String, String> {
    let function = program.instance.get_func(&program.store, name).unwrap();
    let mut results: Vec<_> =
        function.ty(&program.store).results().iter().map(|&kind| Val::default_for_ty(kind)).collect();
    function.call(&mut program.store, given, &mut results).map_err(|error| error.to_string())?;
    Ok(format!("{results:?}"))
}

fn memory(program: &Program) -> &[u8] {
    program.instance.get_memory(&program.store, "memory").unwrap().data(&program.store)
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 1000, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn memory_is_the_same_except_that_its_first_page_is_gone(steps in prop::collection::vec(step(), 1..30)) {
        let linked = module(&steps);
        let protected = protect(&linked).unwrap();
        prop_assert_eq!(is_valid(&protected), Ok(()));
        let (mut before, mut after) = (start(&linked).unwrap(), start(&protected).unwrap());
        for (number, step) in steps.iter().enumerate() {
            let name = number.to_string();
            let ran = run(&mut after, &name, &step.given());
            if step.is_empty() {
                prop_assert!(ran.is_ok(), "{step:?}: {ran:?}");
            } else if step.touches_the_page() {
                prop_assert!(ran.is_err(), "{step:?}: {ran:?}");
            } else {
                prop_assert_eq!(ran, run(&mut before, &name, &step.given()), "{:?}", step);
            }
        }
        prop_assert_eq!(&memory(&before)[PAGE as usize..], memory(&after));
    }
}

#[test]
fn the_host_learns_how_much_is_missing() {
    let mut program = start(&protect(&module(&[])).unwrap()).unwrap();
    assert_eq!(run(&mut program, "move", &[]), Ok("[]".into()));
    let unmapped = program.instance.get_global(&program.store, UNMAPPED).unwrap().get(&program.store);
    assert_eq!(unmapped.i32(), Some(PAGE.cast_signed()));
    assert_eq!(memory(&program).len(), ((LEAST - 1) * PAGE) as usize);
    assert!(memory(&program).starts_with(b"the first bytes there are"));
}
