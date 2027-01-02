use serde_json::Value;

use super::text::Text;

#[derive(Debug, Clone)]
pub struct Json(Value);

impl Json {
    pub fn parse(text: &Text) -> Option<Self> {
        let text = text.read();
        serde_json::from_str(text.strip_prefix('\u{FEFF}').unwrap_or(&text)).ok().map(Self)
    }

    pub fn get(&self, key: &str) -> Option<Self> {
        self.0.as_object()?.get(key).cloned().map(Self)
    }

    pub fn is_record(&self) -> bool {
        self.0.is_object()
    }

    pub fn entries(&self) -> Vec<(String, Self)> {
        let entries = self.0.as_object().into_iter().flatten();
        entries.map(|(key, value)| (key.clone(), Self(value.clone()))).collect()
    }

    pub fn items(&self) -> Vec<Self> {
        self.0.as_array().into_iter().flatten().cloned().map(Self).collect()
    }

    pub fn text(&self) -> Option<Text> {
        self.0.as_str().map(Text::from)
    }

    pub fn number(&self) -> Option<f64> {
        self.0.as_f64()
    }
}
