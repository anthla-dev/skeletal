use js_sys::{Array, JsString, Object, Reflect};
use wasm_bindgen::prelude::*;

use super::text::Text;

const BYTE_ORDER_MARK: &str = "\u{FEFF}";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = JSON)]
    fn parse(text: &JsString) -> Result<JsValue, JsValue>;
}

#[derive(Debug, Clone)]
pub struct Json(JsValue);

impl Json {
    pub fn parse(text: &Text) -> Option<Self> {
        let text = &text.0;
        let start = u32::from(text.starts_with(BYTE_ORDER_MARK, 0));
        parse(&text.slice(start, text.length())).ok().map(Self)
    }

    fn record(&self) -> Option<&Object> {
        self.0.dyn_ref::<Object>().filter(|value| !Array::is_array(value))
    }

    pub fn get(&self, key: &str) -> Option<Self> {
        let value = Reflect::get(self.record()?, &key.into()).ok()?;
        (!value.is_undefined()).then_some(Self(value))
    }

    pub fn is_record(&self) -> bool {
        self.record().is_some()
    }

    pub fn entries(&self) -> Vec<(String, Self)> {
        let Some(record) = self.record() else { return Vec::new() };
        let entry = |entry: JsValue| {
            let entry: Array = entry.unchecked_into();
            (entry.get(0).as_string().unwrap_or_default(), Self(entry.get(1)))
        };
        Object::entries(record).iter().map(entry).collect()
    }

    pub fn items(&self) -> Vec<Self> {
        self.0.dyn_ref::<Array>().map_or_default(|items| items.iter().map(Self).collect())
    }

    pub fn text(&self) -> Option<Text> {
        self.0.dyn_ref::<JsString>().cloned().map(Text)
    }

    pub fn number(&self) -> Option<f64> {
        self.0.as_f64()
    }
}
