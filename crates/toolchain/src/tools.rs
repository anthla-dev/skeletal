use std::slice;

use system::{Contents, Files};

use crate::bundle::unbundle;
use crate::driver::{Answers, Command, DRIVER};

pub const CLANG: &str = "llvm.core.wasm";
pub const ANSWERS: &str = "commands.json";

pub const SYSTEM: &str = "usr";
pub const PB_DS: &str = "usr/gcc";
pub const STANDARD_HEADERS: &str = "usr/include/bits/stdc++.h";
pub const TESTLIB: &str = "usr/include/testlib.h";
pub const FAST_IO: &str = "usr/lib/fast-io.o";
pub const EXCEPTIONS: &str = "usr/lib/exceptions.o";
pub const LIBRARIES: [&str; 2] = ["usr/lib/plain/libc++.a", "usr/lib/plain/libc++abi.a"];
pub const LIBRARIES_WITH_EXCEPTIONS: [&str; 3] =
    ["usr/lib/exceptions/libc++.a", "usr/lib/exceptions/libc++abi.a", "usr/lib/exceptions/libunwind.a"];

const MOST_BYTES: usize = 1 << 30;

#[derive(Debug)]
pub struct Toolbox {
    files: Files,
    answers: Answers,
}

impl Default for Toolbox {
    fn default() -> Self {
        Self { files: Files::new(MOST_BYTES), answers: Answers::default() }
    }
}

impl Toolbox {
    pub fn give(&mut self, name: &str, contents: Vec<u8>) {
        match name {
            ANSWERS => self.answers = serde_json::from_slice(&contents).unwrap_or_default(),
            SYSTEM | PB_DS => {
                let files = unbundle(&contents).unwrap_or_default();
                let contents = Contents::from(contents);
                for (path, part) in files {
                    self.files.put(&format!("{name}/{path}"), contents.part(part));
                }
            }
            _ => self.files.put(name, contents),
        }
    }

    pub(crate) fn files(&self) -> &Files {
        &self.files
    }

    pub(crate) fn learn(&mut self, question: &[String], answer: Vec<Command>) {
        self.answers.insert(question.join(" "), answer);
    }

    pub(crate) fn commands<'a>(&'a self, question: &'a Command) -> Option<&'a [Command]> {
        if question.first().is_some_and(|tool| tool == DRIVER) {
            self.answers.get(&question.join(" ")).map(Vec::as_slice)
        } else {
            Some(slice::from_ref(question))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundle::bundle;

    #[test]
    fn a_folder_comes_as_one_file_and_everything_else_goes_where_its_name_says() {
        let mut toolbox = Toolbox::default();
        let files = [("include/vector", "v"), ("lib/libc.a", "c")];
        let files = files.map(|(path, text)| (path.to_string(), text.as_bytes().to_vec())).into();
        toolbox.give(SYSTEM, bundle(&files).unwrap());
        toolbox.give(TESTLIB, b"t".to_vec());
        let there = toolbox.files();
        let read = ["usr/include/vector", "usr/lib/libc.a", TESTLIB].map(|path| there.get(path).unwrap());
        assert_eq!(read, [b"v", b"c", b"t"]);
    }

    #[test]
    fn what_the_driver_said_earlier_is_known_and_every_other_tool_speaks_for_itself() {
        let mut toolbox = Toolbox::default();
        toolbox.give(ANSWERS, br#"{"clang++ a.cpp":[["clang++","-cc1"],["wasm-ld"]]}"#.to_vec());
        let question = |words: &str| words.split(' ').map(String::from).collect::<Command>();
        assert_eq!(toolbox.commands(&question("clang++ a.cpp")).unwrap().len(), 2);
        assert_eq!(toolbox.commands(&question("clang++ b.cpp")), None);
        assert_eq!(toolbox.commands(&question("strip a.a")).unwrap(), [question("strip a.a")]);
        assert_eq!(toolbox.files().get(ANSWERS), None);
    }
}
