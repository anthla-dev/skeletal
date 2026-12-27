use js_sys::futures::future_to_promise;
use js_sys::{Function, Promise};
use services::{Question, Wishes};
use wasm_bindgen::prelude::*;

use crate::problem::ProblemOfThePage;
use crate::runs::services;
use crate::script::{json, read, tell};

#[wasm_bindgen]
pub struct CodeHelp(services::CodeHelp);

impl CodeHelp {
    fn ask(&self, question: Question, line: u32, column: u32) -> Promise {
        let answer = self.0.ask(question, line, column);
        future_to_promise(async move { Ok(answer.await.map_or(JsValue::NULL, |answer| read(answer.get()))) })
    }
}

#[wasm_bindgen]
impl CodeHelp {
    #[wasm_bindgen(constructor)]
    pub fn new(
        problem: &ProblemOfThePage,
        #[wasm_bindgen(unchecked_param_type = "(event: HelpEvent) => void")] listener: Function,
    ) -> Self {
        Self(services().help(problem.read(), tell(listener)))
    }

    pub fn follow(&self, clangd: bool, squiggles: bool) {
        self.0.follow(Wishes { clangd, squiggles });
    }

    pub fn edited(&self, problem: &ProblemOfThePage) {
        self.0.edited(problem.read());
    }

    pub fn hold(&self, is_held: bool) {
        self.0.hold(is_held);
    }

    pub fn built(&self, problem: &ProblemOfThePage, diagnostics: &str) {
        self.0.built(&problem.read(), json(diagnostics));
    }

    pub fn completion(&self, line: u32, column: u32, trigger: Option<String>) -> Promise {
        self.ask(Question::Completion { trigger }, line, column)
    }

    pub fn hover(&self, line: u32, column: u32) -> Promise {
        self.ask(Question::Hover, line, column)
    }

    #[wasm_bindgen(js_name = signatureHelp)]
    pub fn signature_help(&self, line: u32, column: u32) -> Promise {
        self.ask(Question::SignatureHelp, line, column)
    }

    pub fn definition(&self, line: u32, column: u32) -> Promise {
        self.ask(Question::Definition, line, column)
    }
}
