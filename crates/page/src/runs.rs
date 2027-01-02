use browser::{Task, spawn};
use js_sys::Function;
use services::{Cancel, Services};
use wasm_bindgen::prelude::*;

use crate::problem::{CaseOfThePage, ProblemOfThePage};
use crate::script::tell;

thread_local! {
    static SERVICES: Services = Services::default();
}

pub(crate) fn services() -> Services {
    SERVICES.with(Clone::clone)
}

#[wasm_bindgen]
pub struct Run(Cancel);

#[wasm_bindgen]
impl Run {
    pub fn cancel(&self) {
        self.0.cancel();
    }
}

#[wasm_bindgen(js_name = startRun)]
pub fn start_run(
    problem: &ProblemOfThePage,
    #[wasm_bindgen(unchecked_param_type = "(event: RunEvent) => void")] listener: Function,
) -> Run {
    Run(services().start_run(problem.read(), problem.cases(), tell(listener)))
}

#[wasm_bindgen]
pub struct GccQuestion(Option<Task>);

#[wasm_bindgen]
impl GccQuestion {
    pub fn cancel(&mut self) {
        self.0.take();
    }
}

#[wasm_bindgen(js_name = askGcc)]
pub fn ask_gcc(
    problem: &ProblemOfThePage,
    test: &CaseOfThePage,
    #[wasm_bindgen(unchecked_param_type = "(result: CaseResult) => void")] listener: Function,
) -> GccQuestion {
    let (services, problem, test, tell) = (services(), problem.read(), test.read(), tell(listener));
    GccQuestion(Some(Task::start(async move { tell(services.ask_gcc(&problem, &test).await) })))
}

#[wasm_bindgen(js_name = startEarly)]
pub fn start_early(#[wasm_bindgen(unchecked_param_type = "() => Problem")] current: Function) {
    let problem = move || current.call0(&JsValue::UNDEFINED).unwrap_throw().unchecked_into::<ProblemOfThePage>().read();
    spawn(async move { services().start_early(problem).await });
}
