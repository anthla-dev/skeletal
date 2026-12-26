#![allow(clippy::unwrap_used)]

mod support;

use arbitrary::Unstructured;
use proptest::prelude::*;
use rewrite::{Changes, Position, STACK_BYTES, UNMAPPED, block_from, deepen, protect, sample, trace_back};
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
        max_data_segments: 0,
        max_memories: 1,
        max_memory32_bytes: 2 << 16,
        memory_max_size_required: true,
        max_tables: 1,
        max_table_elements: 100,
        memory64_enabled: false,
        min_funcs: 4,
        min_globals: 1,
        min_memories: 1,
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
    let outcome = outcome.map_err(|error| error.split("(Stored").next().map(str::to_string));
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

fn instructions(module: &[u8]) -> (u32, Vec<(u32, String)>) {
    let mut start = 0;
    let mut all = Vec::new();
    for part in wasmparser::Parser::new(0).parse_all(module) {
        match part.unwrap() {
            wasmparser::Payload::CodeSectionStart { unchecked_range, .. } => {
                start = u32::try_from(unchecked_range.start).unwrap();
            }
            wasmparser::Payload::CodeSectionEntry(body) => {
                for instruction in body.get_operators_reader().unwrap().into_iter_with_offsets() {
                    let (instruction, at) = instruction.unwrap();
                    let name = format!("{instruction:?}").split([' ', '(']).next().unwrap().to_string();
                    all.push((u32::try_from(at).unwrap(), name));
                }
            }
            _ => {}
        }
    }
    (start, all)
}

fn every_instruction_is_found_again(linked: &[u8], ran: &[u8], made: Changes) -> Result<(), TestCaseError> {
    let (start, before) = instructions(linked);
    let (_, after) = instructions(ran);
    let positions: Vec<_> = after.iter().map(|&(at, _)| Position::Byte(at)).collect();
    let origins = trace_back(linked, made, &positions).unwrap();
    let known: std::collections::BTreeMap<_, _> = before.iter().map(|(at, name)| (at - start, name)).collect();
    let mut found = std::collections::BTreeSet::new();
    for ((_, name), origin) in after.iter().zip(origins) {
        let Some(origin) = origin else { continue };
        let was = known.get(&origin);
        prop_assert!(was.is_some(), "{origin} is in the middle of an instruction");
        if was == Some(&name) {
            found.insert(origin);
        }
    }
    prop_assert_eq!(found.len(), known.len());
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
    let protected: Vec<_> = modules.iter().filter_map(|module| protect(module).ok()).collect();
    let paged = protected.iter().filter(|module| names(module).iter().any(|name| name == UNMAPPED)).count();
    println!(
        "{} modules: {} go deeper, {hopping} of them hop, {} can be protected, {paged} of them with a null page",
        modules.len(),
        deeper.len(),
        protected.len()
    );
    assert!(deeper.len() > 60 && hopping > 20 && protected.len() > 10 && paged > 2);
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
    fn a_protected_module_does_the_same_unless_it_traps(seed in seeds()) {
        let Some(module) = generated(&seed) else { return Ok(()) };
        let Ok(protected) = protect(&module) else { return Ok(()) };
        prop_assert_eq!(is_valid(&protected), Ok(()));
        let known = names(&module);
        for (name, given) in functions(&module) {
            if call(&protected, &name, &given).outcome.is_ok() {
                prop_assert_eq!(seen(&module, &name, &given, &known), seen(&protected, &name, &given, &known), "{}", name);
            }
        }
    }

    #[test]
    fn a_sampled_module_does_the_same(seed in seeds()) {
        let Some(module) = generated(&seed) else { return Ok(()) };
        let Ok(sampled) = sample(&module) else {
            prop_assert!(functions(&module).is_empty());
            return Ok(());
        };
        prop_assert_eq!(is_valid(&sampled), Ok(()));
        compare(&module, &sampled)?;
    }

    #[test]
    fn every_instruction_of_a_changed_module_knows_where_it_was(seed in seeds()) {
        let Some(linked) = generated(&seed).filter(|module| !instructions(module).1.is_empty()) else { return Ok(()) };
        for is_sampled in [false, true] {
            let first = if is_sampled { sample(&linked).unwrap() } else { linked.clone() };
            let ran = protect(&first).unwrap_or(first);
            every_instruction_is_found_again(&linked, &ran, Changes { is_sampled, is_deep: false })?;
            if let Ok(Some(deep)) = deepen(&ran, STACK_BYTES) {
                every_instruction_is_found_again(&linked, &deep, Changes { is_sampled, is_deep: true })?;
            }
        }
    }

    #[test]
    fn damaged_modules_are_refused_or_rewritten_but_never_crash_it(seed in seeds(), at: prop::sample::Index, byte: u8, cut: bool) {
        let Some(mut module) = generated(&seed) else { return Ok(()) };
        let at = at.index(module.len());
        if cut { module.truncate(at) } else { module[at] = byte }
        let _ = protect(&module);
        let _ = deepen(&module, 4000);
        let _ = sample(&module);
        let _ = block_from(&module, u32::from(byte) << 3);
        let made = Changes { is_sampled: byte % 2 == 0, is_deep: cut };
        let _ = trace_back(&module, made, &[Position::Byte(u32::from(byte) << 4), Position::Function(byte.into())]);
    }

    #[test]
    fn neither_do_random_bytes(bytes in prop::collection::vec(any::<u8>(), 0..400)) {
        let module = [b"\0asm\x01\0\0\0".as_slice(), &bytes].concat();
        let _ = protect(&module);
        let _ = deepen(&module, 4000);
        let _ = sample(&module);
    }
}
