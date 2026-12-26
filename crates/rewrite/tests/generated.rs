#![allow(clippy::unwrap_used)]

mod support;

use arbitrary::Unstructured;
use proptest::prelude::*;
use rewrite::{check_stack, deepen};
use support::{call, is_valid, show};
use wasm_smith::{Config, Module};
use wasmi::{Val, ValType};

fn generated(seed: &[u8]) -> Option<Vec<u8>> {
    let config = Config {
        bulk_memory_enabled: true,
        canonicalize_nans: true,
        exceptions_enabled: false,
        export_everything: true,
        gc_enabled: false,
        max_imports: 0,
        max_funcs: 10,
        max_instructions: 120,
        max_memories: 1,
        max_memory32_bytes: 1 << 16,
        max_tables: 1,
        max_table_elements: 100,
        memory64_enabled: false,
        min_funcs: 4,
        min_globals: 1,
        multi_value_enabled: false,
        reference_types_enabled: true,
        relaxed_simd_enabled: false,
        shared_everything_threads_enabled: false,
        simd_enabled: false,
        tail_call_enabled: true,
        threads_enabled: false,
        wide_arithmetic_enabled: false,
        custom_page_sizes_enabled: false,
        ..Config::default()
    };
    let mut module = Module::new(config, &mut Unstructured::new(seed)).ok()?;
    module.ensure_termination(300).ok()?;
    Some(module.to_bytes())
}

fn functions(module: &[u8]) -> Vec<(String, Vec<Val>)> {
    let engine = wasmi::Engine::default();
    let Ok(module) = wasmi::Module::new(&engine, module) else { return Vec::new() };
    let zero = |of: &ValType| match of {
        ValType::I32 => Some(Val::I32(3)),
        ValType::I64 => Some(Val::I64(-2)),
        ValType::F32 => Some(Val::F32(0.5.into())),
        ValType::F64 => Some(Val::F64(1.5.into())),
        _ => None,
    };
    let arguments = |export: wasmi::ExportType| {
        let name = export.name().to_string();
        Some((name, export.ty().func()?.params().iter().map(zero).collect::<Option<Vec<_>>>()?))
    };
    module.exports().filter_map(arguments).collect()
}

fn seen(module: &[u8], name: &str, given: &[Val], known: &[String]) -> String {
    let ran = call(module, name, given);
    let globals: Vec<_> = ran.globals.into_iter().filter(|(name, _)| known.contains(name)).collect();
    let outcome = ran.outcome.map(|results| results.iter().map(show).collect::<Vec<_>>());
    format!("{outcome:?} {globals:?}")
}

fn names(module: &[u8]) -> Vec<String> {
    let engine = wasmi::Engine::default();
    wasmi::Module::new(&engine, module).unwrap().exports().map(|export| export.name().to_string()).collect()
}

fn compare(before: &[u8], after: &[u8]) -> Result<(), TestCaseError> {
    let known = names(before);
    for (name, given) in functions(before) {
        prop_assert_eq!(seen(before, &name, &given, &known), seen(after, &name, &given, &known), "{}", name);
    }
    Ok(())
}

fn seeds() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(any::<u8>(), 200..3000)
}

#[test]
fn enough_of_the_generated_modules_can_be_rewritten() {
    let mut noise = 0x2545_F491_4F6C_DD1D_u64;
    let mut random = || {
        noise ^= noise << 13;
        noise ^= noise >> 7;
        noise ^= noise << 17;
        noise.to_le_bytes()[3]
    };
    let modules: Vec<_> =
        (0..600).filter_map(|_| generated(&(0..1500).map(|_| random()).collect::<Vec<_>>())).collect();
    let deeper: Vec<_> = modules.iter().filter_map(|module| deepen(module, 400).ok()?).collect();
    let hopping = deeper
        .iter()
        .filter(|deep| functions(deep).iter().any(|(name, given)| call(deep, name, given).hops > 0))
        .count();
    let checked = modules.iter().filter(|module| check_stack(module).is_ok()).count();
    println!("{} modules: {} go deeper, {hopping} of them hop, {checked} can be checked", modules.len(), deeper.len());
    assert!(deeper.len() > 60 && hopping > 20 && checked > 10);
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 1500, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn a_module_goes_deeper_without_doing_anything_else(seed in seeds(), stack in 400..20_000_u32) {
        let Some(module) = generated(&seed) else { return Ok(()) };
        prop_assert!(is_valid(&module).is_ok());
        if let Ok(Some(deep)) = deepen(&module, stack) {
            prop_assert_eq!(is_valid(&deep), Ok(()));
            compare(&module, &deep)?;
        }
    }

    #[test]
    fn a_checked_module_is_always_valid(seed in seeds()) {
        let Some(module) = generated(&seed) else { return Ok(()) };
        if let Ok(checked) = check_stack(&module) {
            prop_assert_eq!(is_valid(&checked), Ok(()));
        }
    }

    #[test]
    fn damaged_modules_are_refused_or_rewritten_but_never_crash_it(seed in seeds(), at: prop::sample::Index, byte: u8, cut: bool) {
        let Some(mut module) = generated(&seed) else { return Ok(()) };
        let at = at.index(module.len());
        if cut { module.truncate(at) } else { module[at] = byte }
        let _ = check_stack(&module);
        let _ = deepen(&module, 4000);
    }

    #[test]
    fn neither_do_random_bytes(bytes in prop::collection::vec(any::<u8>(), 0..400)) {
        let module = [b"\0asm\x01\0\0\0".as_slice(), &bytes].concat();
        let _ = check_stack(&module);
        let _ = deepen(&module, 4000);
    }
}
