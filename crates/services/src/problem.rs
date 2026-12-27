use std::collections::BTreeMap;

use browser::Text;
use common::files::SOURCE;
use judge::Checker;
use source::{Code, Standard};

#[derive(Debug, Clone)]
pub struct TestCase {
    pub id: String,
    pub input: Text,
    pub expected: Option<Text>,
}

#[derive(Debug, Clone)]
pub struct Problem {
    pub std: Standard,
    pub source: Text,
    pub files: BTreeMap<String, Text>,
    pub time_limit_ms: f64,
    pub memory_limit_mb: f64,
    pub checker: Checker,
    pub eps: f64,
}

impl Problem {
    pub fn code(&self) -> Code {
        Code::read(self.std, self.source.read(), |name| self.files.get(name).map(Text::read))
    }

    pub(crate) fn code_of(&self, helper: &str) -> Option<Code> {
        let source = self.files.get(helper)?.read();
        let text_of = |name: &str| if name == SOURCE { Some(&self.source) } else { self.files.get(name) };
        Some(Code::read(self.std, source, |name| text_of(name).map(Text::read)))
    }

    pub(crate) fn sources(&self) -> Vec<String> {
        [SOURCE.into()].into_iter().chain(self.files.keys().cloned()).collect()
    }
}
