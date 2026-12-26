#![allow(clippy::indexing_slicing, clippy::panic, clippy::unwrap_used)]

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

use explorer::Reply;
use proptest::prelude::*;
use serde_json::{Value, json};
use terminal::{Host, Shell};

#[derive(Default)]
struct World {
    written: RefCell<String>,
    files: RefCell<BTreeMap<String, String>>,
    opened: RefCell<Vec<String>>,
    asked: RefCell<Vec<(u32, String, Value)>>,
    cancelled: RefCell<Vec<u32>>,
    now: Cell<f64>,
    shell: RefCell<Weak<Shell>>,
    stops_when_a_file_opens: Cell<bool>,
}

#[derive(Clone, Default)]
struct Fake(Rc<World>);

impl Host for Fake {
    fn write(&self, text: &str) {
        self.0.written.borrow_mut().push_str(text);
    }

    fn clear_screen(&self) {
        self.0.written.borrow_mut().clear();
    }

    fn columns(&self) -> usize {
        80
    }

    fn now_ms(&self) -> f64 {
        self.0.now.replace(self.0.now.get() + 1125.0)
    }

    fn source(&self) -> String {
        "#include \"lib.h\"\nint main() {}\n".into()
    }

    fn file(&self, name: &str) -> Option<String> {
        self.0.files.borrow().get(name).cloned()
    }

    fn file_names(&self) -> Vec<String> {
        self.0.files.borrow().keys().cloned().collect()
    }

    fn allows_name(&self, name: &str) -> bool {
        !name.contains('/')
    }

    fn is_code(&self, name: &str) -> bool {
        name.split_once('.').is_some_and(|(_, ending)| ending == "cpp")
    }

    fn room_for(&self, _: &str) -> usize {
        20
    }

    fn set_file(&self, name: &str, text: &str) {
        self.0.files.borrow_mut().insert(name.into(), text.into());
    }

    fn remove_file(&self, name: &str) {
        self.0.files.borrow_mut().remove(name);
    }

    fn open_file(&self, name: &str) {
        self.0.opened.borrow_mut().push(name.into());
        if self.0.stops_when_a_file_opens.get() {
            let shell = self.0.shell.borrow().upgrade();
            shell.unwrap().receive("echo typed from inside\r");
        }
    }

    fn compile_command(&self) -> String {
        "g++ main.cpp -o main".into()
    }

    fn ask(&self, question: u32, compiler: &str, body: &str) {
        self.0.asked.borrow_mut().push((question, compiler.into(), serde_json::from_str(body).unwrap()));
    }

    fn cancel(&self, question: u32) {
        self.0.cancelled.borrow_mut().push(question);
    }
}

fn open(files: &[(&str, &str)]) -> (Fake, Rc<Shell>) {
    let fake = Fake::default();
    fake.0.files.borrow_mut().extend(files.iter().map(|(name, text)| ((*name).into(), (*text).into())));
    let shell = Rc::new(Shell::start(fake.clone(), "Ctrl".into()));
    *fake.0.shell.borrow_mut() = Rc::downgrade(&shell);
    (fake, shell)
}

fn after(fake: &Fake, act: impl FnOnce()) -> String {
    fake.0.written.borrow_mut().clear();
    act();
    plain(&fake.0.written.borrow())
}

fn plain(written: &str) -> String {
    let mut shown = String::new();
    let mut rest = written;
    while let Some((before, code)) = rest.split_once("\x1b[") {
        shown.push_str(before);
        let end = code.trim_start_matches(|c: char| c.is_ascii_digit() || c == ';');
        if shown.ends_with('\r') && end.starts_with(['J', 'K']) {
            shown.truncate(shown.rfind('\n').map_or(0, |at| at + 1));
        }
        rest = end.get(1..).unwrap_or_default();
    }
    (shown + rest).replace('\r', "")
}

fn answer(shell: &Shell, fake: &Fake, body: &Value) {
    let question = fake.0.asked.borrow().last().unwrap().0;
    shell.answer(question, Reply::Answered(body.to_string()));
}

fn compiled(fake: &Fake, shell: &Shell) {
    shell.receive("g++ main.cpp -o main\r");
    answer(shell, fake, &json!({ "code": 0 }));
}

const RAN: &str = "ran";

fn ran(stdout: &str) -> Value {
    json!({ "code": 0, "didExecute": true, "execTime": 12, "stdout": [{ "text": stdout }] })
}

#[test]
fn a_program_is_compiled_with_what_it_includes_and_run_on_a_file() {
    let (fake, shell) = open(&[("lib.h", "int x;"), ("other.h", ""), ("in1", "1 2\n")]);
    assert_eq!(
        after(&fake, || shell.receive("g++-13 main.cpp -o main -O2\r")).lines().last().unwrap(),
        "compiling main.cpp on godbolt.org…"
    );
    let (_, compiler, body) = fake.0.asked.borrow()[0].clone();
    assert_eq!((compiler.as_str(), &body["options"]["userArguments"]), ("g132", &json!("-O2")));
    assert_eq!(body["files"], json!([{ "filename": "lib.h", "contents": "int x;" }]));
    let warned = json!({ "code": 0, "stderr": [{ "text": "<source>:1:1: warning: w" }] });
    let shown = after(&fake, || answer(&shell, &fake, &warned));
    assert_eq!(shown, "main.cpp:1:1: warning: w\n$ ");
    shell.receive("time ./main < in1 > out && cat out\r");
    assert_eq!(fake.0.asked.borrow()[1].2["options"]["executeParameters"]["stdin"], "1 2\n");
    let shown = after(&fake, || answer(&shell, &fake, &ran(RAN)));
    assert_eq!(shown, "real 12 ms\nran\n$ ");
}

#[test]
fn input_can_be_typed_with_tabs_and_corrected() {
    let (fake, shell) = open(&[]);
    compiled(&fake, &shell);
    shell.receive("./main\r");
    let shown = after(&fake, || shell.receive("1\t2\r3é😀\x7f\x7f4\n\x15x\x155 6\x04"));
    assert!(shown.starts_with("1 2\n3é😀"), "{shown}");
    assert_eq!(fake.0.asked.borrow()[1].2["options"]["executeParameters"]["stdin"], "1\t2\n34\n5 6\n");
}

#[test]
fn a_late_answer_changes_nothing_after_the_question_was_dropped() {
    let (fake, shell) = open(&[("in1", "")]);
    compiled(&fake, &shell);
    shell.receive("./main < in1 && echo never\r");
    let shown = after(&fake, || shell.receive("half\x03"));
    assert_eq!(shown, "^C\n$ ");
    assert_eq!(*fake.0.cancelled.borrow(), [2]);
    assert_eq!(after(&fake, || answer(&shell, &fake, &ran(RAN))), "");
    shell.receive("./main < in1\r");
    assert_eq!(after(&fake, || shell.answer(2, Reply::Unreachable)), "");
    assert_eq!(after(&fake, || answer(&shell, &fake, &ran(RAN))), "ran\n$ ");
}

#[test]
fn what_is_typed_while_a_program_runs_waits_for_it_in_order() {
    let (fake, shell) = open(&[]);
    shell.receive("g++ main.cpp -o main\r");
    let shown = after(&fake, || {
        shell.receive("echo one\r");
        shell.type_test_command();
        shell.receive(" > out");
        shell.type_compile_command();
        shell.type_test_command();
    });
    assert_eq!(shown, "");
    let shown = after(&fake, || answer(&shell, &fake, &json!({ "code": 0 })));
    assert_eq!(shown.lines().last().unwrap(), "$ g++ main.cpp -o main && ./main < in1");
    assert!(shown.contains("$ echo one\none\n"), "{shown}");
}

#[test]
fn a_new_problem_forgets_programs_and_leaves_the_new_files_alone() {
    let (fake, shell) = open(&[]);
    compiled(&fake, &shell);
    shell.receive("cat > out\r");
    shell.receive("text\r");
    fake.0.files.borrow_mut().clear();
    assert_eq!(after(&fake, || shell.new_problem()), "^C\n$ ");
    assert!(fake.0.files.borrow().is_empty());
    let shown = after(&fake, || shell.receive("./main\r"));
    assert!(shown.contains("./main: No such file or directory (compile it first, with g++)"), "{shown}");
}

#[test]
fn a_file_holds_what_fits_and_says_so() {
    let (fake, shell) = open(&[("out", "123456789012345")]);
    let shown = after(&fake, || shell.receive("echo abcdefgh >> out\r"));
    assert!(shown.contains("[out was cut off at 0.0 MB: files can hold 32 MB in all]"), "{shown}");
    assert_eq!(fake.0.files.borrow()["out"], "123456789012345abcde");
}

#[test]
fn the_time_of_a_command_that_is_not_a_program_is_measured() {
    let (fake, shell) = open(&[]);
    let shown = after(&fake, || shell.receive("time echo -n x\r"));
    assert!(shown.ends_with("x\nreal 1.13 s\n$ "), "{shown}");
    assert!(after(&fake, || shell.receive("time\r")).ends_with("$ time\n$ "));
}

#[test]
fn a_call_from_inside_a_call_waits_its_turn() {
    let (fake, shell) = open(&[]);
    fake.0.stops_when_a_file_opens.set(true);
    let shown = after(&fake, || shell.receive("code in1 && echo after\r"));
    assert!(shown.contains("after\n$ echo typed from inside\ntyped from inside\n"), "{shown}");
    assert_eq!(*fake.0.opened.borrow(), ["in1"]);
}

proptest! {
    #[test]
    fn whatever_happens_a_new_line_can_always_be_typed(
        steps in prop::collection::vec((0..9u8, "(echo |cat |\\./main|g\\+\\+ main\\.cpp|< in1|> out|&&|;| |[a-z\"'\\\\\r\t\\x03\\x04\\x0c\\x15\\x17\\x7f]|\\x1b\\[[ABCDHF]){0,8}"), 0..25)
    ) {
        let (fake, shell) = open(&[("in1", "1\n")]);
        for (step, keys) in steps {
            match step {
                0 => shell.stop(),
                1 => shell.new_problem(),
                2 => shell.clear(),
                3 => shell.type_compile_command(),
                4 => shell.type_test_command(),
                5 | 6 if !fake.0.asked.borrow().is_empty() => answer(&shell, &fake, &ran(RAN)),
                _ => shell.receive(&keys),
            }
        }
        shell.receive("\x03\x03\x03");
        let shown = after(&fake, || shell.receive("echo still here\r"));
        prop_assert!(shown.ends_with("still here\n$ "), "{shown:?}");
    }
}
