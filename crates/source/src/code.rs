use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::facts::{Facts, facts, included};
use crate::standard::Standard;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Code {
    pub std: Standard,
    pub source: String,
    pub files: BTreeMap<String, String>,
}

impl Code {
    pub fn read(std: Standard, source: String, text_of: impl Fn(&str) -> Option<String>) -> Self {
        let files = included(&source, text_of).into_iter().collect();
        Self { std, source, files }
    }

    pub fn has(&self, fact: impl Fn(&Facts) -> bool) -> bool {
        fact(&facts(&self.source)) || self.files.values().any(|text| fact(&facts(text)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_comes_with_the_files_that_it_includes_and_no_others() {
        let text_of = |name: &str| {
            let text = match name {
                "a.h" => "#include \"b.h\"\n",
                "b.h" => "void f() { throw 1; }\n",
                "c.h" => "#include \"testlib.h\"\n",
                _ => return None,
            };
            Some(text.into())
        };
        let code = Code::read(Standard::Cpp23, "#include \"a.h\"\n#include \"d.h\"\n".into(), text_of);
        assert_eq!(code.files.keys().collect::<Vec<_>>(), ["a.h", "b.h"]);
        assert!(code.has(|facts| facts.uses_exceptions));
        assert!(!code.has(|facts| facts.uses_testlib));
    }
}
