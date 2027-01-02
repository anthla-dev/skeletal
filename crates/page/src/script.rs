use js_sys::{Function, JSON};
use serde::Serialize;
use serde::de::DeserializeOwned;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(typescript_custom_section)]
const TYPES: &str = "import type { Problem, TestCase } from '../core/problem';
import type { CaseResult, Diagnostic, HelpEvent, RunEvent, Scope, Statement } from './contract';
";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = reportError)]
    fn report_error(error: &JsValue);
}

pub(crate) fn json<T: DeserializeOwned>(text: &str) -> T {
    #[expect(clippy::expect_used, reason = "TypeScript takes its types from here")]
    serde_json::from_str(text).expect("the page sent something unknown")
}

pub(crate) fn read(json: &str) -> JsValue {
    JSON::parse(json).unwrap_or_default()
}

pub(crate) fn to_script(value: &impl Serialize) -> JsValue {
    #[expect(clippy::expect_used, reason = "every value here has names as keys and no writer that can fail")]
    read(&serde_json::to_string(value).expect("this has no JSON"))
}

pub(crate) trait OrReport<T> {
    fn or_report(self) -> Option<T>;
}

impl<T> OrReport<T> for Result<T, JsValue> {
    fn or_report(self) -> Option<T> {
        self.inspect_err(report_error).ok()
    }
}

pub(crate) fn tell<T: Serialize>(listener: Function) -> impl Fn(T) + 'static {
    move |event| {
        listener.call1(&JsValue::UNDEFINED, &to_script(&event)).or_report();
    }
}
