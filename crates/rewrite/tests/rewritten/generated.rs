use std::mem::{Discriminant, discriminant};

use arbitrary::Unstructured;
use proptest::prelude::*;
use rewrite::{Changes, Parts, Position, UNMAPPED, block_from, copy, deepen, mark, protect, sample, split, trace_back};
use wasm_smith::{Config, Module};
use wasmi::{Val, ValType};
use wasmparser::Operator;

use crate::support::{COMBINATIONS, Compiled, Ran, attach_to, compile, is_valid, ran, show};

type Kind<'a> = Discriminant<Operator<'a>>;

fn config() -> Config {
    Config {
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
        table_max_size_required: true,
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
    }
}

fn made(config: Config, seed: &[u8]) -> Option<Vec<u8>> {
    let mut module = Module::new(config, &mut Unstructured::new(seed)).ok()?;
    module.ensure_termination(300).ok()?;
    Some(module.to_bytes())
}

fn generated(seed: &[u8]) -> Option<Vec<u8>> {
    made(config(), seed)
}

fn generated_to_split(seed: &[u8]) -> Option<Vec<u8>> {
    let with_data = Config {
        allow_start_export: false,
        bulk_memory_enabled: false,
        max_data_segments: 3,
        reference_types_enabled: false,
        tail_call_enabled: false,
        ..config()
    };
    made(with_data, seed)
}

fn functions(module: &Compiled) -> Vec<(String, Vec<Val>)> {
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

fn seen(ran: Ran, known: &Compiled) -> String {
    let globals: Vec<_> = ran.globals.into_iter().filter(|(name, _)| known.has(name)).collect();
    let outcome = ran.outcome.map(|results| results.iter().map(show).collect::<Vec<_>>());
    let outcome = outcome.map_err(|error| error.split("(Stored").next().map(str::to_string));
    format!("{outcome:?} {globals:?}")
}

fn compare(before: &[u8], after: &[u8]) -> Result<(), TestCaseError> {
    let (before, after) = (compile(before), compile(after));
    for (name, given) in functions(&before) {
        let [was, is] = [&before, &after].map(|module| seen(module.call(&name, &given), &before));
        prop_assert_eq!(was, is, "{}", name);
    }
    Ok(())
}

fn instructions(module: &[u8]) -> Vec<(u32, Kind<'_>)> {
    let mut all = Vec::new();
    for part in wasmparser::Parser::new(0).parse_all(module) {
        if let wasmparser::Payload::CodeSectionEntry(body) = part.unwrap() {
            for instruction in body.get_operators_reader().unwrap().into_iter_with_offsets() {
                let (instruction, at) = instruction.unwrap();
                all.push((u32::try_from(at).unwrap(), discriminant(&instruction)));
            }
        }
    }
    all
}

fn start_of_code(module: &[u8]) -> Option<u32> {
    wasmparser::Parser::new(0).parse_all(module).find_map(|part| match part.unwrap() {
        wasmparser::Payload::CodeSectionStart { unchecked_range, .. } => u32::try_from(unchecked_range.start).ok(),
        _ => None,
    })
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
    let seeds: Vec<Vec<_>> = (0..600).map(|_| (0..1500).map(|_| random()).collect()).collect();
    let modules: Vec<_> = seeds.iter().filter_map(|seed| generated(seed)).collect();
    let deeper: Vec<_> = modules.iter().filter_map(|module| deepen(module, 400).ok()?).collect();
    let hops = |deep: &Compiled| functions(deep).iter().any(|(name, given)| deep.call(name, given).hops > 0);
    let hopping = deeper.iter().filter(|deep| hops(&compile(deep))).count();
    let protected: Vec<_> = modules.iter().filter_map(|module| protect(module).ok()).collect();
    let paged = protected.iter().filter(|module| compile(module).has(UNMAPPED)).count();
    let halves = [true, false].repeat(5);
    let in_parts: Vec<_> = seeds
        .iter()
        .filter_map(|seed| generated_to_split(seed))
        .filter_map(|module| Some((split(&module, &halves).ok()?, module)))
        .collect();
    let attaches = |(parts, module): &(Parts, Vec<u8>)| {
        functions(&compile(module))
            .iter()
            .any(|(name, given)| ran(attach_to(parts, 1).map_err(|error| error.to_string()), name, given).hops > 0)
    };
    let attaching = in_parts.iter().filter(|split| attaches(split)).count();
    println!(
        "{} modules: {} go deeper, {hopping} of them hop, {} can be protected, {paged} of them with a null page, \
         {} can be split, {attaching} of them need the rest",
        modules.len(),
        deeper.len(),
        protected.len(),
        in_parts.len()
    );
    assert!(deeper.len() > 60 && hopping > 20 && protected.len() > 10 && paged > 2);
    assert!(in_parts.len() > 60 && attaching > 60);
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
        let (module, protected) = (compile(&module), compile(&protected));
        for (name, given) in functions(&module) {
            let ran = protected.call(&name, &given);
            if ran.outcome.is_ok() {
                prop_assert_eq!(seen(module.call(&name, &given), &module), seen(ran, &module), "{}", name);
            }
        }
    }

    #[test]
    fn a_sampled_module_does_the_same(seed in seeds()) {
        let Some(module) = generated(&seed) else { return Ok(()) };
        let Ok(sampled) = sample(&module) else {
            prop_assert!(functions(&compile(&module)).is_empty());
            return Ok(());
        };
        prop_assert_eq!(is_valid(&sampled), Ok(()));
        compare(&module, &sampled)?;
    }

    #[test]
    fn a_marked_module_does_the_same(seed in seeds()) {
        let Some(module) = generated(&seed) else { return Ok(()) };
        let Ok(marked) = mark(&module) else {
            prop_assert!(functions(&compile(&module)).is_empty());
            return Ok(());
        };
        prop_assert_eq!(is_valid(&marked), Ok(()));
        compare(&module, &marked)?;
    }

    #[test]
    fn a_split_module_does_the_same(seed in seeds(), often in prop::collection::vec(any::<bool>(), 10)) {
        let Some(module) = generated_to_split(&seed) else { return Ok(()) };
        let Ok(parts) = split(&module, &often) else { return Ok(()) };
        for part in [&parts.main, &parts.data, &parts.rest] {
            prop_assert_eq!(is_valid(part), Ok(()));
        }
        let whole = compile(&module);
        for (name, given) in functions(&whole) {
            let (was, is) = (whole.call(&name, &given), ran(attach_to(&parts, 1).map_err(|error| error.to_string()), &name, &given));
            prop_assert!(is.hops <= 1);
            prop_assert!(was.memory == is.memory, "{}", name);
            prop_assert_eq!(seen(was, &whole), seen(is, &whole), "{}", name);
        }
    }

    #[test]
    fn every_instruction_of_a_changed_module_knows_where_it_was(seed in seeds()) {
        let Some(linked) = generated(&seed) else { return Ok(()) };
        let Some(start) = start_of_code(&linked) else { return Ok(()) };
        let changed = COMBINATIONS.map(|made| (made, copy(&linked, made)));
        let before = instructions(&linked);
        for (made, ran) in &changed {
            let after = instructions(ran);
            let positions: Vec<_> = after.iter().map(|&(at, _)| Position::Byte(at)).collect();
            let mut is_found = vec![false; before.len()];
            for ((_, kind), origin) in after.iter().zip(trace_back(&linked, *made, &positions).unwrap()) {
                let Some(origin) = origin else { continue };
                let was = before.binary_search_by_key(&(start + origin), |&(at, _)| at);
                prop_assert!(was.is_ok(), "{origin} is in the middle of an instruction");
                is_found[was.unwrap()] |= before[was.unwrap()].1 == *kind;
            }
            prop_assert!(!is_found.contains(&false));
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
        let _ = mark(&module);
        let _ = split(&module, &[cut, !cut, cut, !cut]);
        let _ = block_from(&module, u32::from(byte) << 3);
        let made = Changes { is_sampled: byte % 2 == 0, is_deep: cut };
        let _ = copy(&module, made);
        let _ = trace_back(&module, made, &[Position::Byte(u32::from(byte) << 4), Position::Function(byte.into())]);
    }

    #[test]
    fn neither_do_random_bytes(bytes in prop::collection::vec(any::<u8>(), 0..400)) {
        let module = [b"\0asm\x01\0\0\0".as_slice(), &bytes].concat();
        let _ = protect(&module);
        let _ = deepen(&module, 4000);
        let _ = sample(&module);
        let _ = mark(&module);
        let _ = split(&module, &[]);
    }
}
