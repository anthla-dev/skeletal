use rewrite::{Changes, HOPS};
use wasmi::{Caller, Config, Engine, ExportType, Extern, ExternType, Func, Instance, Linker, Module, Store, Val};

pub(crate) const COMBINATIONS: [Changes; 4] = [
    Changes { is_sampled: false, is_deep: false },
    Changes { is_sampled: false, is_deep: true },
    Changes { is_sampled: true, is_deep: false },
    Changes { is_sampled: true, is_deep: true },
];

pub(crate) struct Compiled {
    engine: Engine,
    module: Module,
}

pub(crate) struct Program {
    pub(crate) store: Store<u32>,
    pub(crate) instance: Instance,
}

pub(crate) struct Ran {
    pub(crate) outcome: Result<Vec<Val>, String>,
    pub(crate) hops: u32,
    pub(crate) globals: Vec<(String, String)>,
}

pub(crate) fn wat(text: &str) -> Vec<u8> {
    wat::parse_str(text).unwrap()
}

pub(crate) fn is_valid(module: &[u8]) -> Result<(), String> {
    wasmparser::Validator::new().validate_all(module).map(drop).map_err(|error| error.to_string())
}

pub(crate) fn compile(module: &[u8]) -> Compiled {
    let mut config = Config::default();
    config.set_max_recursion_depth(100_000).set_max_stack_height(64 << 20);
    let engine = Engine::new(&config);
    Compiled { module: Module::new(&engine, module).unwrap(), engine }
}

impl Compiled {
    pub(crate) fn exports(&self) -> impl Iterator<Item = ExportType<'_>> {
        self.module.exports()
    }

    pub(crate) fn has(&self, name: &str) -> bool {
        self.exports().any(|export| export.name() == name)
    }

    pub(crate) fn start(&self) -> Result<Program, String> {
        let mut store = Store::new(&self.engine, 0);
        let mut linker = Linker::new(&self.engine);
        for import in self.module.imports().filter(|import| import.module() == HOPS) {
            let ExternType::Func(of) = import.ty() else { panic!("{import:?}") };
            let name = import.name().to_string();
            let hop = Func::new(&mut store, of.clone(), move |mut caller: Caller<'_, u32>, given, results| {
                *caller.data_mut() += 1;
                let Some(Extern::Func(entry)) = caller.get_export(&name) else { panic!("{name} is missing") };
                entry.call(&mut caller, given, results)
            });
            linker.define(HOPS, import.name(), hop).unwrap();
        }
        let instance = linker.instantiate_and_start(&mut store, &self.module).map_err(|error| error.to_string())?;
        Ok(Program { store, instance })
    }

    pub(crate) fn call(&self, name: &str, given: &[Val]) -> Ran {
        let mut program = match self.start() {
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
}

pub(crate) fn show(value: &Val) -> String {
    match value {
        Val::I32(_) | Val::I64(_) | Val::F32(_) | Val::F64(_) => format!("{value:?}"),
        _ => "reference".into(),
    }
}

pub(crate) fn number(ran: &Ran) -> i32 {
    match ran.outcome.as_deref() {
        Ok([Val::I32(value)]) => *value,
        other => panic!("{other:?}"),
    }
}
