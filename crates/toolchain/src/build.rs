use std::mem;

use common::files::SOURCE;
use common::limits::{MB, max_memory_bytes, stack_mb};
use serde::{Deserialize, Serialize};
use source::{Code, Facts, facts, read_log};
use system::{Contents, Files, Setup, Stop};

use crate::driver::{COMPILER, Command, TEMPORARY, answer_in, asking};
use crate::flags::{Dialect, NOT_OPTIMIZED, PROGRAM, folder_of_headers};
use crate::tools::{ANSWERS, EXCEPTIONS, FAST_IO, PB_DS, SYSTEM, TESTLIB, Toolbox};

const OWN_TESTLIB: &str = "testlib.h";
const LONGEST_LOG: usize = 16 * MB as usize;
const NOTHING_MADE: &str = "the compiler made nothing";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Program {
    pub name: String,
    #[serde(flatten)]
    pub code: Code,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Order {
    Check(Program),
    Build { program: Program, memory_limit_mb: f64 },
    Tool { args: Command, made: String },
    Question(Command),
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Needs {
    pub tools: Vec<&'static str>,
    pub header: Option<&'static str>,
}

#[derive(Debug)]
pub struct End {
    pub files: Files,
    pub said: String,
    pub stopped: Option<Stop>,
    pub thrown: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Built {
    pub ok: bool,
    pub log: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Wanted {
    File(String),
    OnlyTheLog,
    TheAnswer,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum State {
    Asking,
    Running(usize),
    Failed,
    Crashed(String),
}

#[derive(Debug, Default)]
struct Extra {
    compile: Vec<String>,
    link: Vec<String>,
}

#[derive(Debug)]
pub struct Build {
    question: Command,
    wanted: Wanted,
    needs: Needs,
    name: String,
    extra: Extra,
    own: Vec<(String, Contents)>,
    files: Option<Files>,
    state: State,
    log: String,
}

impl Build {
    pub fn new(order: Order) -> Self {
        match order {
            Order::Check(program) => Self::program(program, None),
            Order::Build { program, memory_limit_mb } => Self::program(program, Some(memory_limit_mb)),
            Order::Tool { args, made } => Self::plain(args, Wanted::File(made)),
            Order::Question(args) => Self::plain(args, Wanted::TheAnswer),
        }
    }

    fn plain(question: Command, wanted: Wanted) -> Self {
        Self {
            question,
            wanted,
            needs: Needs::default(),
            name: SOURCE.into(),
            extra: Extra::default(),
            own: Vec::new(),
            files: None,
            state: State::Running(0),
            log: String::new(),
        }
    }

    fn program(Program { name, code }: Program, memory_limit_mb: Option<f64>) -> Self {
        let Code { std, source, files } = code;
        let main = facts(&source);
        let others: Vec<_> = files.values().map(|text| facts(text)).collect();
        let any = |fact: fn(&Facts) -> bool| fact(&main) || others.iter().any(fact);
        let dialect = Dialect { standard: std, exceptions: any(|facts| facts.uses_exceptions) };
        let (uses_testlib, uses_pb_ds) = (any(|facts| facts.uses_testlib), any(|facts| facts.uses_pb_ds));

        let mut tools = vec![ANSWERS, SYSTEM];
        let mut extra = Extra::default();
        if uses_testlib && !files.contains_key(OWN_TESTLIB) {
            tools.push(TESTLIB);
        }
        if uses_pb_ds {
            tools.push(PB_DS);
            extra.compile.extend(folder_of_headers(PB_DS));
        }
        let (question, wanted) = if let Some(memory_limit_mb) = memory_limit_mb {
            tools.push(FAST_IO);
            tools.extend(dialect.exceptions.then_some(EXCEPTIONS));
            tools.extend(dialect.libraries());
            extra.compile.extend(uses_testlib.then(|| NOT_OPTIMIZED.into()));
            let stack = stack_mb(memory_limit_mb) * f64::from(MB);
            let most = max_memory_bytes(memory_limit_mb);
            extra.link = vec!["-z".into(), format!("stack-size={stack}"), format!("--max-memory={most}")];
            (dialect.build(), Wanted::File(PROGRAM.into()))
        } else {
            (dialect.check(), Wanted::OnlyTheLog)
        };
        let header = main.starts_with_standard_headers.then(|| dialect.header());
        let own = files.into_iter().filter(|(name, _)| name != SYSTEM).chain([(name.clone(), source)]);
        Self {
            needs: Needs { tools, header },
            name,
            extra,
            own: own.map(|(name, text)| (name, text.into_bytes().into())).collect(),
            ..Self::plain(question, wanted)
        }
    }

    pub fn needs(&self) -> &Needs {
        &self.needs
    }

    pub fn next(&mut self, toolbox: &Toolbox) -> Option<Setup> {
        let State::Running(number) = self.state else { return None };
        let Some(commands) = toolbox.commands(&self.question) else {
            self.state = State::Asking;
            return Some(running(asking(&self.question), with_stand_ins(toolbox.files().clone(), &self.question)));
        };
        if self.wanted == Wanted::TheAnswer {
            return None;
        }
        self.needs.header = self.needs.header.filter(|header| toolbox.files().get(header).is_some());
        let command = self.varied(commands.get(number)?);
        let files = self.files.take().unwrap_or_else(|| {
            let mut files = toolbox.files().clone();
            for (name, contents) in mem::take(&mut self.own) {
                files.put(&name, contents);
            }
            files
        });
        Some(running(command, files))
    }

    fn varied(&self, command: &[String]) -> Command {
        let with_name = |word: &String| if word == SOURCE { self.name.clone() } else { word.clone() };
        let mut words: Command = command.iter().map(with_name).collect();
        if words.get(1).is_some_and(|word| word == COMPILER) {
            let header = self.needs.header.map(|header| ["-include-pch".into(), header.into()]);
            words.extend(self.extra.compile.iter().cloned().chain(header.into_iter().flatten()));
        } else {
            words.extend_from_slice(&self.extra.link);
        }
        words
    }

    pub fn ran(&mut self, toolbox: &mut Toolbox, End { files, said, stopped, thrown }: End) {
        let went_well = match (stopped, thrown) {
            (Some(Stop::Exit(code)), _) => code == 0,
            (None, None) => true,
            (_, why) => {
                self.log.push_str(&said);
                self.state = State::Crashed(why.unwrap_or_default());
                return;
            }
        };
        let was = mem::replace(&mut self.state, State::Failed);
        if was == State::Asking && went_well {
            let answer = answer_in(&said);
            if !answer.is_empty() {
                toolbox.learn(&self.question, answer);
                self.state = State::Running(0);
                return;
            }
        }
        self.log.push_str(&said);
        let State::Running(number) = was else { return };
        self.files = Some(files);
        if went_well {
            self.state = State::Running(number + 1);
        } else if self.needs.header.is_some() && read_log(&self.log, |_| false).blames_precompiled_headers {
            self.needs.header = None;
            self.log.clear();
            self.state = State::Running(0);
        }
    }

    pub fn made(&self, toolbox: &Toolbox) -> Option<Vec<u8>> {
        if !matches!(self.state, State::Running(_)) {
            return None;
        }
        match &self.wanted {
            Wanted::File(name) => self.files.as_ref()?.get(name).map(Vec::from),
            Wanted::TheAnswer => serde_json::to_vec(&toolbox.commands(&self.question)?).ok(),
            Wanted::OnlyTheLog => None,
        }
    }

    pub fn built(&self) -> Built {
        let is_missing = |name: &String| self.files.as_ref().is_none_or(|files| files.get(name).is_none());
        let (ok, reason) = match (&self.state, &self.wanted) {
            (State::Crashed(why), _) => (false, Some(why.clone())),
            (State::Failed, _) => (false, None),
            (_, Wanted::File(name)) if is_missing(name) => (false, Some(NOTHING_MADE.into())),
            _ => (true, None),
        };
        Built { ok, log: self.log.clone(), reason }
    }
}

fn running(args: Command, files: Files) -> Setup {
    Setup { args, files: Some(files), output_limit: usize::MAX, keep_stderr: LONGEST_LOG, ..Setup::default() }
}

fn with_stand_ins(mut files: Files, question: &[String]) -> Files {
    let named = question.iter().skip(1).filter(|word| !word.starts_with('-')).cloned();
    for name in named.chain([format!("{TEMPORARY}{SOURCE}")]) {
        files.put(&name, Vec::new());
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use source::Standard;
    use std::collections::BTreeMap;

    const COMPILE: [&str; 6] = ["clang++", COMPILER, "-main-file-name", SOURCE, "-O2", SOURCE];
    const LINK: [&str; 4] = ["wasm-ld", "main.o", "-o", PROGRAM];
    const CPP_23: &str = "usr/c++23.pch";

    fn words(words: &[&str]) -> Command {
        words.iter().copied().map(String::from).collect()
    }

    fn code(source: &str) -> Code {
        Code { std: Standard::Cpp23, source: source.into(), files: BTreeMap::new() }
    }

    fn main(code: Code) -> Program {
        Program { name: SOURCE.into(), code }
    }

    fn program(source: &str) -> Program {
        main(code(source))
    }

    fn build_of(program: Program) -> Build {
        Build::new(Order::Build { program, memory_limit_mb: 256.0 })
    }

    fn toolbox(tools: &[&str]) -> Toolbox {
        let mut toolbox = Toolbox::default();
        for dialect in Dialect::ALL {
            toolbox.learn(&dialect.build(), vec![words(&COMPILE), words(&LINK)]);
            toolbox.learn(&dialect.check(), vec![words(&COMPILE)]);
        }
        for name in tools {
            toolbox.give(name, name.as_bytes().into());
        }
        toolbox
    }

    fn end(files: Files, code: i32, said: &str) -> End {
        let stopped = (code != 0).then_some(Stop::Exit(code));
        End { files, said: said.into(), stopped, thrown: stopped.map(|_| "unreachable".into()) }
    }

    fn step(
        build: &mut Build,
        toolbox: &mut Toolbox,
        act: impl FnOnce(&mut Files) -> (i32, &'static str),
    ) -> Vec<String> {
        let setup = build.next(toolbox).unwrap();
        let mut files = setup.files.unwrap();
        let (code, said) = act(&mut files);
        build.ran(toolbox, end(files, code, said));
        setup.args
    }

    fn ended(build: &mut Build, toolbox: &Toolbox) -> Built {
        assert!(build.next(toolbox).is_none());
        build.built()
    }

    fn tools(program: Program) -> (Vec<&'static str>, Option<&'static str>) {
        let Needs { tools, header } = build_of(program).needs;
        (tools, header)
    }

    #[test]
    fn a_program_is_compiled_and_then_linked() {
        let mut toolbox = toolbox(&[CPP_23]);
        let mut build = build_of(program("#include <bits/stdc++.h>\n"));
        let compile = step(&mut build, &mut toolbox, |files| {
            assert_eq!(files.get(SOURCE).unwrap(), b"#include <bits/stdc++.h>\n");
            files.put("main.o", b"object".to_vec());
            (0, "a warning\n")
        });
        assert_eq!(compile, [&COMPILE[..], &["-include-pch", CPP_23]].concat());
        let link = step(&mut build, &mut toolbox, |files| {
            assert_eq!(files.get("main.o").unwrap(), b"object");
            files.put(PROGRAM, b"program".to_vec());
            (0, "another\n")
        });
        assert_eq!(link, [&LINK[..], &["-z", "stack-size=268435456", "--max-memory=536870912"]].concat());
        let went_well = Built { ok: true, log: "a warning\nanother\n".into(), reason: None };
        assert_eq!(ended(&mut build, &toolbox), went_well);
        assert_eq!(build.made(&toolbox).unwrap(), b"program");
    }

    #[test]
    fn a_mistake_ends_a_build_and_so_does_a_crash() {
        let mut toolbox = toolbox(&[]);
        let mut build = build_of(program("int main() {"));
        step(&mut build, &mut toolbox, |files| {
            files.put(PROGRAM, b"a file of the problem".to_vec());
            (1, "main.cpp:1:13: error: expected '}'\n")
        });
        let mistake = Built { ok: false, log: "main.cpp:1:13: error: expected '}'\n".into(), reason: None };
        assert_eq!(ended(&mut build, &toolbox), mistake);
        assert_eq!(build.made(&toolbox), None);

        let mut build = build_of(program("int main() {}"));
        let files = build.next(&toolbox).unwrap().files.unwrap();
        let thrown = Some("memory access out of bounds".to_string());
        build.ran(&mut toolbox, End { thrown: thrown.clone(), ..end(files, 0, "PLEASE\n") });
        assert_eq!(ended(&mut build, &toolbox), Built { ok: false, log: "PLEASE\n".into(), reason: thrown });
    }

    #[test]
    fn a_build_that_makes_nothing_did_not_go_well() {
        let mut toolbox = toolbox(&[]);
        let mut build = build_of(program("int main() {}"));
        step(&mut build, &mut toolbox, |_| (0, ""));
        step(&mut build, &mut toolbox, |_| (0, ""));
        assert_eq!(ended(&mut build, &toolbox).reason.as_deref(), Some(NOTHING_MADE));
    }

    #[test]
    fn a_check_only_needs_the_compiler_and_makes_nothing() {
        let mut toolbox = toolbox(&[]);
        let mut build = Build::new(Order::Check(program("#include <testlib.h>\nvoid f() { throw 1; }")));
        let needs = Needs { tools: vec![ANSWERS, SYSTEM, TESTLIB], header: Some("usr/c++23-exceptions.pch") };
        assert_eq!(build.needs(), &needs);
        assert_eq!(step(&mut build, &mut toolbox, |_| (0, "a warning\n")), COMPILE);
        assert_eq!(ended(&mut build, &toolbox), Built { ok: true, log: "a warning\n".into(), reason: None });
        assert_eq!(build.made(&toolbox), None);
    }

    #[test]
    fn a_program_gets_what_it_uses_in_any_of_its_files() {
        let plain = [ANSWERS, SYSTEM, FAST_IO, "usr/lib/plain/libc++.a", "usr/lib/plain/libc++abi.a"];
        assert_eq!(tools(program("#include <vector>\n")), (plain.to_vec(), None));
        assert_eq!(tools(program("#include <bits/stdc++.h>\n")), (plain.to_vec(), Some(CPP_23)));

        let files = |text: &str| BTreeMap::from([("a.h".to_string(), text.to_string())]);
        let with =
            |text: &str| tools(main(Code { files: files(text), std: Standard::Cpp20, ..code("#include \"a.h\"\n") })).0;
        assert_eq!(with("#include <ext/pb_ds/assoc_container.hpp>\n"), [&plain[..2], &[PB_DS], &plain[2..]].concat());
        assert_eq!(with("#include \"testlib.h\"\n"), [&plain[..2], &[TESTLIB], &plain[2..]].concat());
        let throws = with("void f() { throw 1; }\n");
        assert!(throws.contains(&EXCEPTIONS) && throws.contains(&"usr/lib/exceptions/libunwind.a"), "{throws:?}");
        assert!(!throws.iter().any(|tool| tool.contains("plain")), "{throws:?}");
    }

    #[test]
    fn a_header_is_waited_for_only_if_it_fits_the_start_of_the_program() {
        let header = |std, source| tools(main(Code { std, ..code(source) })).1;
        let throws = "#include <bits/stdc++.h>\nvoid f() { throw 1; }";
        assert_eq!(header(Standard::Cpp20, throws), Some("usr/c++20-exceptions.pch"));
        assert_eq!(header(Standard::Cpp20, "#include <bits/stdc++.h>\n"), Some("usr/c++20.pch"));
        assert_eq!(header(Standard::Cpp20, "#define int long long\n#include <bits/stdc++.h>\n"), None);
    }

    #[test]
    fn a_header_that_is_not_there_in_time_is_not_used() {
        let mut toolbox = toolbox(&[]);
        let mut build = build_of(program("#include <bits/stdc++.h>\n"));
        assert_eq!(step(&mut build, &mut toolbox, |_| (0, "")), COMPILE);
    }

    #[test]
    fn a_header_that_clang_cannot_use_is_left_out_and_not_talked_about() {
        let mut toolbox = toolbox(&[CPP_23]);
        let mut build = build_of(program("#include <bits/stdc++.h>\n"));
        step(&mut build, &mut toolbox, |_| (1, "error: precompiled file 'a' was compiled with another option\n"));
        let again = step(&mut build, &mut toolbox, |files| {
            assert!(files.get(SOURCE).is_some());
            (1, "main.cpp:2:1: error: a mistake\n")
        });
        assert_eq!(again, COMPILE);
        let mistake = Built { ok: false, log: "main.cpp:2:1: error: a mistake\n".into(), reason: None };
        assert_eq!(ended(&mut build, &toolbox), mistake);
    }

    #[test]
    fn a_checker_has_its_own_name_and_is_not_optimized_if_it_uses_testlib() {
        let mut toolbox = toolbox(&[]);
        let checker = Program { name: "checker.cpp".into(), ..program("#include \"testlib.h\"\n") };
        let mut build = build_of(checker);
        let compile = step(&mut build, &mut toolbox, |files| {
            assert!(files.get("checker.cpp").is_some() && files.get(SOURCE).is_none());
            (0, "")
        });
        let named = ["clang++", COMPILER, "-main-file-name", "checker.cpp", "-O2", "checker.cpp", NOT_OPTIMIZED];
        assert_eq!(compile, named);
    }

    #[test]
    fn a_file_of_the_problem_comes_before_ours_but_never_in_place_of_the_system() {
        let toolbox = toolbox(&["usr/include/vector"]);
        let files = ["usr", "vector", OWN_TESTLIB].map(|name| (name.into(), "own".into()));
        let order = main(Code { files: files.into(), ..code("#include \"testlib.h\"\n") });
        assert!(!tools(order.clone()).0.contains(&TESTLIB));
        let files = build_of(order).next(&toolbox).unwrap().files.unwrap();
        assert_eq!(files.get("usr/include/vector").unwrap(), b"usr/include/vector");
        assert_eq!([files.get("vector").unwrap(), files.get(OWN_TESTLIB).unwrap()], [b"own", b"own"]);
    }

    #[test]
    fn the_driver_is_asked_once_for_what_nobody_has_told_yet() {
        let mut toolbox = Toolbox::default();
        let args = words(&["clang++", "-c", "a.cpp", "-o", "a.o"]);
        let order = Order::Tool { args: args.clone(), made: "a.o".into() };
        let mut build = Build::new(order.clone());
        let asked = step(&mut build, &mut toolbox, |files| {
            assert!(files.get("a.cpp").is_some() && files.get("tmp/main.cpp").is_some());
            (0, " \"clang++\" \"-cc1\" \"a.cpp\"\n")
        });
        assert_eq!(asked, ["clang++", "-###", "-c", "a.cpp", "-o", "a.o"]);
        let make = |files: &mut Files| {
            files.put("a.o", b"object".to_vec());
            (0, "")
        };
        assert_eq!(step(&mut build, &mut toolbox, make), ["clang++", "-cc1", "a.cpp"]);
        assert!(ended(&mut build, &toolbox).ok);
        assert_eq!(build.made(&toolbox).unwrap(), b"object");

        let mut again = Build::new(order);
        assert_eq!(step(&mut again, &mut toolbox, make), ["clang++", "-cc1", "a.cpp"]);
        let mut question = Build::new(Order::Question(args));
        assert!(ended(&mut question, &toolbox).ok);
        assert_eq!(question.made(&toolbox).unwrap(), br#"[["clang++","-cc1","a.cpp"]]"#);
    }

    #[test]
    fn a_question_without_an_answer_is_a_mistake() {
        for (code, said) in [(1, "clang++: error: unknown argument\n"), (0, "nothing to do\n")] {
            let mut toolbox = Toolbox::default();
            let mut build = Build::new(Order::Question(words(&["clang++", "-wrong"])));
            step(&mut build, &mut toolbox, |_| (code, said));
            assert_eq!(ended(&mut build, &toolbox), Built { ok: false, log: said.into(), reason: None });
        }
    }

    #[test]
    fn any_other_tool_just_runs() {
        let mut toolbox = Toolbox::default();
        let args = words(&["strip", "a.a", "-o", "b.a"]);
        let mut build = Build::new(Order::Tool { args: args.clone(), made: "b.a".into() });
        let strip = |files: &mut Files| {
            files.put("b.a", b"small".to_vec());
            (0, "")
        };
        assert_eq!(step(&mut build, &mut toolbox, strip), args);
        assert!(ended(&mut build, &toolbox).ok);
        assert_eq!(build.made(&toolbox).unwrap(), b"small");
    }
}
