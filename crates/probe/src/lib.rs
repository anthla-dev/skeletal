#![cfg(target_family = "wasm")]
#![forbid(unsafe_code)]

mod events;

use std::rc::Rc;

use js_sys::futures::future_to_promise;
use js_sys::{Function, Promise};
use problem::{CaseId, Problem};
use serde_json::Value;
use services::{Cancel, Question, Services, Wishes};
use wasm_bindgen::prelude::*;
use wasm_bindgen::{throw_str, throw_val};

thread_local! {
    static SERVICES: Services = Services::default();
}

fn services() -> Services {
    SERVICES.with(Clone::clone)
}

fn open(saved: &str) -> Problem {
    match problem::open(&saved.into(), Problem::new("".into())) {
        Ok(opened) if opened.left_out.is_none() => opened.problem,
        Ok(opened) => throw_str(&opened.left_out.unwrap_or_default()),
        Err(why) => throw_str(&why),
    }
}

fn tell(listener: &Function, event: &Value) {
    if let Err(error) = listener.call1(&JsValue::UNDEFINED, &event.to_string().into()) {
        throw_val(error);
    }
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
pub fn start_run(saved: &str, listener: Function) -> Run {
    let problem = Rc::new(open(saved));
    let ids: Vec<CaseId> = problem.tests.iter().map(|test| test.id).collect();
    let tests = problem.tests.clone();
    Run(services().start_run(problem, tests, move |event| tell(&listener, &events::of_a_run(&event, &ids))))
}

#[wasm_bindgen]
pub struct CodeHelp(services::CodeHelp);

#[wasm_bindgen]
impl CodeHelp {
    #[wasm_bindgen(constructor)]
    pub fn new(saved: &str, listener: Function) -> Self {
        Self(services().help(open(saved), move |event| tell(&listener, &events::of_help(&event))))
    }

    pub fn follow(&self, clangd: bool, squiggles: bool) {
        self.0.follow(Wishes { clangd, squiggles });
    }

    pub fn edited(&self, saved: &str) {
        self.0.edited(open(saved));
    }

    pub fn ask(&self, about: &str, trigger: Option<String>, line: u32, column: u32) -> Promise {
        let Some(question) = Question::about(about, trigger) else { throw_str("no such question") };
        let answer = self.0.ask(question, line, column);
        future_to_promise(async move { Ok(answer.await.map_or(JsValue::NULL, |answer| answer.get().into())) })
    }
}
