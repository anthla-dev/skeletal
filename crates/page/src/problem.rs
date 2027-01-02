use js_sys::{Array, JsString, Object};
use serde::de::DeserializeOwned;
use serde_json::Value;
use services::{Problem, TestCase};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(typescript_type = "Problem")]
    pub type ProblemOfThePage;
    #[wasm_bindgen(method, getter)]
    fn std(this: &ProblemOfThePage) -> String;
    #[wasm_bindgen(method, getter)]
    fn source(this: &ProblemOfThePage) -> JsString;
    #[wasm_bindgen(method, getter)]
    fn files(this: &ProblemOfThePage) -> Object;
    #[wasm_bindgen(method, getter, js_name = timeLimitMs)]
    fn time_limit_ms(this: &ProblemOfThePage) -> f64;
    #[wasm_bindgen(method, getter, js_name = memoryLimitMb)]
    fn memory_limit_mb(this: &ProblemOfThePage) -> f64;
    #[wasm_bindgen(method, getter)]
    fn checker(this: &ProblemOfThePage) -> String;
    #[wasm_bindgen(method, getter)]
    fn eps(this: &ProblemOfThePage) -> f64;
    #[wasm_bindgen(method, getter)]
    fn tests(this: &ProblemOfThePage) -> Array;

    #[wasm_bindgen(typescript_type = "TestCase")]
    pub type CaseOfThePage;
    #[wasm_bindgen(method, getter)]
    fn id(this: &CaseOfThePage) -> String;
    #[wasm_bindgen(method, getter)]
    fn input(this: &CaseOfThePage) -> JsString;
    #[wasm_bindgen(method, getter)]
    fn expected(this: &CaseOfThePage) -> Option<JsString>;
}

fn named<T: DeserializeOwned>(name: String) -> T {
    #[expect(clippy::expect_used, reason = "TypeScript takes these names from here")]
    serde_json::from_value(Value::String(name)).expect("the page sent an unknown name")
}

impl CaseOfThePage {
    pub(crate) fn read(&self) -> TestCase {
        TestCase { id: self.id(), input: self.input().into(), expected: self.expected().map(Into::into) }
    }
}

impl ProblemOfThePage {
    pub(crate) fn read(&self) -> Problem {
        let files = Object::entries(&self.files());
        let file = |entry: JsValue| {
            let file: Array = entry.unchecked_into();
            (String::from(file.get(0).unchecked_into::<JsString>()), file.get(1).unchecked_into::<JsString>().into())
        };
        Problem {
            std: named(self.std()),
            source: self.source().into(),
            files: files.iter().map(file).collect(),
            time_limit_ms: self.time_limit_ms(),
            memory_limit_mb: self.memory_limit_mb(),
            checker: named(self.checker()),
            eps: self.eps(),
        }
    }

    pub(crate) fn cases(&self) -> Vec<TestCase> {
        self.tests().iter().map(|test| test.unchecked_into::<CaseOfThePage>().read()).collect()
    }
}
