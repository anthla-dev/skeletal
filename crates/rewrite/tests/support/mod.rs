#![allow(dead_code, unreachable_pub, clippy::panic, clippy::unwrap_used)]

use rewrite::{ENTER, HOPS};
use wasmi::{Caller, Config, Engine, Extern, ExternType, Func, Instance, Linker, Module, Store, Val};

pub struct Ran {
    pub outcome: Result<Vec<Val>, String>,
    pub hops: u32,
    pub globals: Vec<(String, String)>,
}

pub struct Program {
    pub store: Store<u32>,
    pub instance: Instance,
}

pub fn wat(text: &str) -> Vec<u8> {
    wat::parse_str(text).unwrap()
}

pub fn is_valid(module: &[u8]) -> Result<(), String> {
    wasmparser::Validator::new().validate_all(module).map(drop).map_err(|error| error.to_string())
}

pub fn start(bytes: &[u8]) -> Result<Program, String> {
    let mut config = Config::default();
    config.set_max_recursion_depth(100_000).set_max_stack_height(64 << 20);
    let engine = Engine::new(&config);
    let module = Module::new(&engine, bytes).map_err(|error| error.to_string())?;
    let mut store = Store::new(&engine, 0);
    let mut linker = Linker::new(&engine);
    for import in module.imports().filter(|import| import.module() == HOPS) {
        let ExternType::Func(of) = import.ty() else { panic!("{import:?}") };
        let enter = format!("{ENTER}{}", import.name());
        let hop = Func::new(&mut store, of.clone(), move |mut caller: Caller<'_, u32>, given, results| {
            *caller.data_mut() += 1;
            let Some(Extern::Func(entry)) = caller.get_export(&enter) else { panic!("{enter} is missing") };
            entry.call(&mut caller, given, results)
        });
        linker.define(HOPS, import.name(), hop).unwrap();
    }
    let instance = linker.instantiate_and_start(&mut store, &module).map_err(|error| error.to_string())?;
    Ok(Program { store, instance })
}

pub fn call(bytes: &[u8], name: &str, given: &[Val]) -> Ran {
    let mut program = match start(bytes) {
        Ok(program) => program,
        Err(error) => return Ran { outcome: Err(error), hops: 0, globals: Vec::new() },
    };
    let function = program.instance.get_func(&program.store, name).unwrap();
    let count = function.ty(&program.store).results().len();
    let mut results = vec![Val::I32(0); count];
    let outcome = function.call(&mut program.store, given, &mut results).map_err(|error| error.to_string());
    let globals = program
        .instance
        .exports(&program.store)
        .filter_map(|export| Some((export.name().to_string(), export.into_global()?)))
        .collect::<Vec<_>>()
        .into_iter()
        .map(|(global, value)| (global, show(&value.get(&program.store))))
        .collect();
    Ran { outcome: outcome.map(|()| results), hops: *program.store.data(), globals }
}

pub fn show(value: &Val) -> String {
    match value {
        Val::I32(_) | Val::I64(_) | Val::F32(_) | Val::F64(_) => format!("{value:?}"),
        _ => "reference".into(),
    }
}

pub fn number(ran: &Ran) -> i32 {
    match ran.outcome.as_deref() {
        Ok([Val::I32(value)]) => *value,
        other => panic!("{other:?}"),
    }
}
