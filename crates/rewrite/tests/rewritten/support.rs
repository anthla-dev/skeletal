use rewrite::{Changes, HOPS, Parts};
use wasmi::{
    Caller, Config, Engine, Error, ExportType, Extern, ExternType, Func, Instance, Linker, Module, Store, Val,
};

pub(crate) const COMBINATIONS: [Changes; 4] = [
    Changes { is_sampled: false, is_deep: false },
    Changes { is_sampled: false, is_deep: true },
    Changes { is_sampled: true, is_deep: false },
    Changes { is_sampled: true, is_deep: true },
];

pub(crate) const MISSING: &str = "the rest is missing";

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
    pub(crate) memory: Vec<u8>,
}

pub(crate) fn wat(text: &str) -> Vec<u8> {
    wat::parse_str(text).unwrap()
}

pub(crate) fn is_valid(module: &[u8]) -> Result<(), String> {
    wasmparser::Validator::new().validate_all(module).map(drop).map_err(|error| error.to_string())
}

fn engine() -> Engine {
    let mut config = Config::default();
    config.set_max_recursion_depth(100_000).set_max_stack_height(64 << 20);
    Engine::new(&config)
}

pub(crate) fn compile(module: &[u8]) -> Compiled {
    let engine = engine();
    Compiled { module: Module::new(&engine, module).unwrap(), engine }
}

pub(crate) fn attach_to(parts: &Parts, comes_at: u32) -> Result<Program, Error> {
    let engine = engine();
    let [main, data, rest] = [&parts.main, &parts.data, &parts.rest].map(|part| Module::new(&engine, part).unwrap());
    let mut store = Store::new(&engine, 0);
    let twice = Func::wrap(&mut store, |value: i32| value.wrapping_mul(2));
    let attach = Func::wrap(&mut store, move |mut caller: Caller<'_, u32>| -> Result<(), Error> {
        *caller.data_mut() += 1;
        if *caller.data() < comes_at {
            return Err(Error::new(MISSING));
        }
        let mut linker = Linker::new(rest.engine());
        linker.define("host", "twice", twice)?;
        for import in rest.imports().filter(|import| import.module() == "main") {
            linker.define("main", import.name(), caller.get_export(import.name()).unwrap())?;
        }
        linker.instantiate_and_start(&mut caller, &rest).map(drop)
    });
    let mut linker = Linker::new(&engine);
    linker.define("host", "twice", twice)?;
    linker.define("rest", "attach", attach)?;
    let instance = linker.instantiate_and_start(&mut store, &main)?;
    linker.instance(&mut store, "main", instance)?;
    linker.instantiate_and_start(&mut store, &data)?;
    Ok(Program { store, instance })
}

impl Program {
    pub(crate) fn call(&mut self, name: &str, given: &[Val]) -> Result<Vec<Val>, String> {
        let function = self.instance.get_func(&self.store, name).unwrap();
        let mut results = vec![Val::I32(0); function.ty(&self.store).results().len()];
        function.call(&mut self.store, given, &mut results).map_err(|error| error.to_string())?;
        Ok(results)
    }

    fn exports(&self) -> impl Iterator<Item = (String, Extern)> {
        self.instance.exports(&self.store).map(|export| (export.name().to_string(), export.into_extern()))
    }

    pub(crate) fn memory(&self) -> Vec<u8> {
        let memory = self.exports().find_map(|(_, item)| item.into_memory());
        memory.map_or(Vec::new(), |memory| memory.data(&self.store).to_vec())
    }

    fn ran(mut self, name: &str, given: &[Val]) -> Ran {
        let outcome = self.call(name, given);
        let globals = self.exports().filter_map(|(name, item)| Some((name, item.into_global()?)));
        let globals = globals.map(|(name, global)| (name, show(&global.get(&self.store)))).collect();
        Ran { outcome, hops: *self.store.data(), globals, memory: self.memory() }
    }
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
        let twice = Func::wrap(&mut store, |value: i32| value.wrapping_mul(2));
        linker.define("host", "twice", twice).unwrap();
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
        ran(self.start(), name, given)
    }
}

pub(crate) fn ran(started: Result<Program, String>, name: &str, given: &[Val]) -> Ran {
    match started {
        Ok(program) => program.ran(name, given),
        Err(error) => Ran { outcome: Err(error), hops: 0, globals: Vec::new(), memory: Vec::new() },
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
