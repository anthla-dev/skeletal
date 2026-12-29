use std::borrow::Cow;
use std::collections::BTreeMap;

use common::files::SOURCE;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use source::Standard;

use crate::on_codeforces;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SourceFile {
    pub filename: String,
    pub contents: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Build {
    pub compiler: String,
    pub name: String,
    pub source: String,
    pub args: Vec<String>,
    pub files: Vec<SourceFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct Code {
    pub std: Standard,
    pub source: String,
    pub files: BTreeMap<String, String>,
}

impl Code {
    pub fn judge_request(self, stdin: &str) -> String {
        let Self { std, source, files } = self;
        let args = [format!("-std={}", std.name()), "-O2".into(), "-DONLINE_JUDGE".into()];
        let files = files.into_iter().map(|(filename, contents)| SourceFile { filename, contents }).collect();
        let build =
            Build { compiler: on_codeforces(std).id.into(), name: SOURCE.into(), source, args: args.into(), files };
        build.run_request(stdin)
    }
}

pub fn quoted(argument: &str) -> Cow<'_, str> {
    let plain = |c: char| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c);
    if !argument.is_empty() && argument.chars().all(plain) {
        Cow::Borrowed(argument)
    } else {
        Cow::Owned(format!("'{}'", argument.replace('\'', r"'\''")))
    }
}

impl Build {
    pub fn compile_request(&self) -> String {
        self.request(json!({
            "compilerOptions": { "skipAsm": true, "executorRequest": false },
            "filters": { "binary": true, "execute": false },
        }))
    }

    pub fn run_request(&self, stdin: &str) -> String {
        self.request(json!({
            "compilerOptions": { "skipAsm": true, "executorRequest": true },
            "filters": { "execute": true },
            "executeParameters": { "args": [], "stdin": stdin },
        }))
    }

    fn request(&self, mut options: Value) -> String {
        if let Some(options) = options.as_object_mut() {
            let arguments: Vec<_> = self.args.iter().map(|argument| quoted(argument)).collect();
            options.insert("userArguments".into(), arguments.join(" ").into());
            options.insert("tools".into(), json!([]));
            options.insert("libraries".into(), json!([]));
        }
        json!({
            "source": self.source,
            "options": options,
            "lang": "c++",
            "allowStoreCodeDebug": false,
            "files": self.files,
        })
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build() -> Build {
        Build {
            compiler: "g162".into(),
            name: "main.cpp".into(),
            source: "int main() {}\n".into(),
            args: vec!["-O2".into(), "-DX=a b".into(), "-DY='q'".into()],
            files: vec![SourceFile { filename: "lib.h".into(), contents: "int x;\n".into() }],
        }
    }

    #[test]
    fn a_compile_links_without_running_assembly_or_keeping_the_code() {
        let expected = json!({
            "source": "int main() {}\n",
            "options": {
                "userArguments": r"-O2 '-DX=a b' '-DY='\''q'\'''",
                "tools": [],
                "libraries": [],
                "compilerOptions": { "skipAsm": true, "executorRequest": false },
                "filters": { "binary": true, "execute": false },
            },
            "lang": "c++",
            "allowStoreCodeDebug": false,
            "files": [{ "filename": "lib.h", "contents": "int x;\n" }],
        });
        assert_eq!(serde_json::from_str::<Value>(&build().compile_request()).unwrap(), expected);
    }

    #[test]
    fn a_problem_s_code_is_built_as_codeforces_builds_it() {
        let files = BTreeMap::from([("lib.h".into(), "int x;\n".into())]);
        let code = Code { std: Standard::Cpp20, source: "int main() {}\n".into(), files };
        let request: Value = serde_json::from_str(&code.judge_request("5\n")).unwrap();
        assert_eq!(request["options"]["userArguments"], "-std=c++20 -O2 -DONLINE_JUDGE");
        assert_eq!(request["options"]["executeParameters"]["stdin"], "5\n");
        assert_eq!(request["files"], json!([{ "filename": "lib.h", "contents": "int x;\n" }]));
    }

    #[test]
    fn a_run_gives_the_program_its_input() {
        let request: Value = serde_json::from_str(&build().run_request("3\n1 2 3\n")).unwrap();
        assert_eq!(request["options"]["executeParameters"], json!({ "args": [], "stdin": "3\n1 2 3\n" }));
        assert_eq!(request["options"]["compilerOptions"], json!({ "skipAsm": true, "executorRequest": true }));
        assert_eq!(request["options"]["filters"], json!({ "execute": true }));
    }

    #[test]
    fn only_arguments_that_need_it_are_quoted_the_way_a_shell_reads_them() {
        for plain in ["-O2", "-std=c++20", "-fsanitize=address,undefined", "-Wl,-z,stack-size=268435456", "-DMAX=1e5+7"]
        {
            assert_eq!(quoted(plain), plain);
        }
        let quotes = ["", "a b", "$HOME", "it's", "-D\"x\""].map(quoted);
        assert_eq!(quotes, ["''", "'a b'", "'$HOME'", r"'it'\''s'", "'-D\"x\"'"]);
    }
}
