use common::files::{SOURCE, without_dot_slash};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Plan {
    pub(crate) source: String,
    pub(crate) program: String,
    pub(crate) args: Vec<String>,
}

const TAKES_VALUE: [&str; 6] = ["-D", "-U", "-I", "-include", "-isystem", "-x"];
const NO_PROGRAM: [&str; 6] = ["-c", "-S", "-E", "-M", "-MM", "-shared"];

pub(crate) trait Folder {
    fn has(&self, name: &str) -> bool;
    fn is_code(&self, name: &str) -> bool;
    fn allows(&self, name: &str) -> bool;
}

pub(crate) fn plan(command: &str, words: &[String], folder: &impl Folder) -> Result<Plan, String> {
    let error = |message: String| Err(format!("{command}: error: {message}"));
    let is_source = |name: &str| name == SOURCE || (folder.is_code(name) && folder.has(name));
    let mut args = Vec::new();
    let mut program = "a.out";
    let mut source = None;
    let mut words = words.iter().map(String::as_str);
    while let Some(word) = words.next() {
        if let Some(joined) = word.strip_prefix("-o") {
            let name = if joined.is_empty() { words.next().unwrap_or_default() } else { joined };
            if name.is_empty() {
                return error("missing filename after '-o'".into());
            }
            if !folder.allows(name) || is_source(name) {
                return error(format!("can't write the program to '{name}'"));
            }
            program = name;
        } else if TAKES_VALUE.contains(&word) {
            let Some(value) = words.next() else { return error(format!("missing argument to '{word}'")) };
            args.extend([word.into(), value.into()]);
        } else if NO_PROGRAM.contains(&word) {
            return error(format!("{word} isn't supported here; compile straight to a program with -o"));
        } else if word.starts_with('-') {
            args.push(word.into());
        } else {
            let name = without_dot_slash(word);
            if !is_source(name) {
                return error(if folder.has(name) {
                    format!("{word}: not a C++ file (name C++ files .cpp)")
                } else {
                    format!("{word}: No such file or directory (the editor's code is {SOURCE})")
                });
            }
            if source.is_some_and(|known| known != name) {
                return error("compile one .cpp file at a time".into());
            }
            source = Some(name);
        }
    }
    match source {
        Some(source) => Ok(Plan { source: source.into(), program: program.into(), args }),
        None => Err(format!("{command}: fatal error: no input files (the editor's code is {SOURCE})")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(line: &str) -> Vec<String> {
        line.split_whitespace().map(Into::into).collect()
    }

    struct Fake<'a>(&'a [&'a str]);

    impl Folder for Fake<'_> {
        fn has(&self, name: &str) -> bool {
            self.0.contains(&name)
        }

        fn is_code(&self, name: &str) -> bool {
            name.split_once('.').is_some_and(|(_, ending)| ending == "cpp")
        }

        fn allows(&self, name: &str) -> bool {
            !name.contains('/')
        }
    }

    fn planned(line: &str, files: &[&str]) -> Result<Plan, String> {
        plan("g++", &strings(line), &Fake(files))
    }

    fn made(source: &str, program: &str, args: &str) -> Plan {
        Plan { source: source.into(), program: program.into(), args: strings(args) }
    }

    #[test]
    fn flags_stay_as_they_are_and_the_source_and_the_name_of_the_program_are_picked_out() {
        let flags =
            "-O2 -Wall -Wl,--stack=268435456 -Wconversion -fsanitize=address,undefined -D_GLIBCXX_DEBUG -std=c++20";
        assert_eq!(planned(&format!("main.cpp -o sol.exe {flags}"), &[]), Ok(made("main.cpp", "sol.exe", flags)));
        assert_eq!(planned("-O2 ./main.cpp", &[]), Ok(made("main.cpp", "a.out", "-O2")));
        assert_eq!(planned("-D LOCAL -x c++ -omain main.cpp", &[]), Ok(made("main.cpp", "main", "-D LOCAL -x c++")));
        assert_eq!(planned("main.cpp ./main.cpp", &[]), Ok(made("main.cpp", "a.out", "")));
    }

    #[test]
    fn the_command_to_start_with_compiles_the_code_in_the_editor() {
        let flags = "-std=c++20 -O2 -Wall -Wextra -Wshadow -DLOCAL -D_GLIBCXX_DEBUG -fsanitize=address,undefined -g";
        assert_eq!(planned(crate::DEFAULT_COMMAND.trim_start_matches("g++"), &[]), Ok(made("main.cpp", "main", flags)));
    }

    #[test]
    fn other_code_in_the_editor_compiles_too_one_file_at_a_time() {
        assert_eq!(planned("brute.cpp -o brute", &["brute.cpp", "in1"]), Ok(made("brute.cpp", "brute", "")));
        for (line, files, message) in [
            ("main.cpp brute.cpp", ["brute.cpp"], "g++: error: compile one .cpp file at a time"),
            ("in1", ["in1"], "g++: error: in1: not a C++ file (name C++ files .cpp)"),
            ("a.cpp", ["in1"], "g++: error: a.cpp: No such file or directory (the editor's code is main.cpp)"),
            ("main.cpp -o b.cpp", ["b.cpp"], "g++: error: can't write the program to 'b.cpp'"),
        ] {
            assert_eq!(planned(line, &files), Err(message.into()));
        }
    }

    #[test]
    fn commands_that_make_no_program_or_would_write_over_the_code_are_turned_down() {
        for (line, message) in [
            ("-O2", "g++: fatal error: no input files (the editor's code is main.cpp)"),
            ("main.cpp -c", "g++: error: -c isn't supported here; compile straight to a program with -o"),
            ("main.cpp -o", "g++: error: missing filename after '-o'"),
            ("main.cpp -o main.cpp", "g++: error: can't write the program to 'main.cpp'"),
            ("main.cpp -o ../x", "g++: error: can't write the program to '../x'"),
            ("main.cpp -D", "g++: error: missing argument to '-D'"),
        ] {
            assert_eq!(planned(line, &[]), Err(message.into()));
        }
    }
}
