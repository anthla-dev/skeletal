use browser::stand_in::settle;

use crate::world::{COMPILE, NO_FILES, Terminal};

const MISSING: &str = "skeletal: ./main: No such file or directory (compile it first, with g++)";

#[test]
fn typed_lines_become_the_input_at_the_end_of_input() {
    let t = Terminal::with_program(&[]);
    for keys in ["./main\r", "hello\r", "wor", "\x7f", "ld\x04"] {
        t.keys(keys);
    }
    assert_eq!(t.last_input(), "hello\nwold\n");
    let hint = "type the input, then press Ctrl+D to run";
    assert_eq!(t.last(7), ["$ ./main", hint, "hello", "wold", "HELLO", "WOLD", "$"]);
}

#[test]
fn input_can_be_typed_with_tabs_and_corrected() {
    let t = Terminal::with_program(&[]);
    t.keys("./main\r");
    t.keys("1\t2\r3é😀\x7f\x7f4\n\x15x\x155 6\x04");
    assert_eq!(t.last_input(), "1\t2\n34\n5 6\n");
}

#[test]
fn an_interrupt_ends_the_wait_for_input_and_the_rest_of_the_line() {
    let t = Terminal::with_program(&[]);
    t.keys("./main; echo never\r");
    t.keys("\x03");
    assert_eq!(t.asked(), 1);
    assert_eq!(t.last(3), ["type the input, then press Ctrl+D to run", "^C", "$"]);
}

#[test]
fn an_interrupt_ends_a_compile_or_a_run() {
    let t = Terminal::open(&[("in1", "")]);
    t.hold();
    t.keys("g++ main.cpp -o main && echo never\r");
    assert!(t.is_waiting());
    t.keys("ignored\x03");
    assert!(!t.is_waiting());
    assert_eq!(t.last(2), ["^C", "$"]);
    t.answer();
    assert_eq!(t.last(2), ["^C", "$"]);
    assert_eq!(t.run("ls"), ["in1  main.cpp", "$"]);
}

#[test]
fn what_is_typed_while_a_command_runs_waits_for_it_in_order() {
    let t = Terminal::open(&[]);
    t.hold();
    t.keys("g++ main.cpp -o main\r");
    t.keys("echo one\r");
    t.types_test_command();
    t.keys(" > out");
    t.types_compile_command();
    t.types_test_command();
    assert_eq!(t.line(), "compiling main.cpp on godbolt.org…");
    t.answer();
    assert_eq!(t.last(3), ["$ echo one", "one", &format!("$ {COMPILE} && ./main < in1")]);
    t.keys("\x15g++ main.cpp\r");
    t.keys("half");
    t.answer();
    assert_eq!(t.line(), "$ half");
}

#[test]
fn the_compile_command_replaces_a_half_typed_line_and_waits_for_enter() {
    let t = Terminal::open(&[]);
    t.keys("./main < i\x1b[D\x1b[D");
    t.types_compile_command();
    t.types_compile_command();
    assert_eq!((t.line(), t.column()), (format!("$ {COMPILE}"), 28));
    assert_eq!(t.asked(), 0);
    t.keys(" -g\r");
    assert_eq!(t.body(0)["options"]["userArguments"], "-Wall -g");
    t.keys("\x1b[A");
    assert_eq!(t.line(), format!("$ {COMPILE} -g"));
}

#[test]
fn the_compile_command_waits_for_a_run_and_takes_the_place_of_its_input() {
    let t = Terminal::with_program(&[("in1", "")]);
    t.hold();
    t.keys("./main < in1\r");
    t.types_compile_command();
    assert_eq!(t.line(), "running on godbolt.org…");
    t.answer();
    assert_eq!(t.line(), format!("$ {COMPILE}"));
    t.keys("\x15./main\r");
    t.keys("1 2\r3");
    t.types_compile_command();
    assert_eq!(t.last(3), ["1 2", "3^C", &format!("$ {COMPILE}")]);
    assert_eq!(t.asked(), 2);
}

#[test]
fn the_test_command_runs_the_program_on_the_first_input() {
    let t = Terminal::with_program(&[("in1", "one\n")]);
    t.keys("echo half");
    for _ in 0..2 {
        t.types_test_command();
        assert_eq!(t.line(), "$ ./main < in1");
    }
    assert_eq!(t.asked(), 1);
    assert_eq!(t.run(""), ["ONE", "$"]);
    t.types_test_command();
    t.keys("0");
    assert_eq!(t.line(), "$ ./main < in10");
}

#[test]
fn the_test_command_without_a_program_says_to_compile_first() {
    let t = Terminal::open(&[("in1", "1\n")]);
    t.types_test_command();
    assert_eq!(t.run(""), [MISSING, "$"]);
    assert_eq!(t.asked(), 0);
}

#[test]
fn the_test_goes_after_a_compile_command_that_waits_for_enter() {
    let t = Terminal::open(&[("in1", "one\n")]);
    t.types_compile_command();
    for _ in 0..2 {
        t.types_test_command();
        assert_eq!(t.line(), format!("$ {COMPILE} && ./main < in1"));
    }
    t.types_compile_command();
    assert_eq!(t.line(), format!("$ {COMPILE}"));
    assert_eq!(t.asked(), 0);
    t.types_test_command();
    assert_eq!(t.run(""), ["ONE", "$"]);
    assert_eq!(t.asked(), 2);
    t.types_test_command();
    assert_eq!(t.line(), "$ ./main < in1");
}

#[test]
fn the_test_command_takes_the_program_s_name_from_the_compile_command() {
    let t = Terminal::open(&[("in1", "one\n"), ("gen.cpp", "")]);
    for (command, name) in [
        ("g++ main.cpp -o sol", "sol"),
        ("g++ -O2 main.cpp", "a.out"),
        ("g++ gen.cpp -o gen && g++-13 main.cpp -o x && ./gen > in1", "x"),
        ("echo hi", "main"),
        ("g++ main.cpp -o \"x", "main"),
        ("g++ main.cpp -o main.cpp", "main"),
    ] {
        *t.world.compile_command.borrow_mut() = command.into();
        t.types_test_command();
        assert_eq!(t.line(), format!("$ ./{name} < in1"));
    }
    let both = "g++ main.cpp -o sol && ./sol < in1";
    *t.world.compile_command.borrow_mut() = both.into();
    t.types_compile_command();
    t.types_test_command();
    assert_eq!(t.line(), format!("$ {both}"));
}

#[test]
fn the_test_command_waits_for_a_run_and_takes_the_place_of_its_input() {
    let t = Terminal::with_program(&[("in1", "one\n")]);
    t.keys("./main\r");
    t.keys("1 2\r3");
    t.types_test_command();
    assert_eq!(t.last(3), ["1 2", "3^C", "$ ./main < in1"]);
    t.hold();
    t.keys("\r");
    t.types_compile_command();
    t.types_test_command();
    t.types_test_command();
    let asked = t.asked();
    t.answer();
    assert_eq!(t.last(2), ["ONE", &format!("$ {COMPILE} && ./main < in1")]);
    assert_eq!(t.asked(), asked);
}

#[test]
fn a_stop_ends_a_run_and_a_new_problem_forgets_the_programs() {
    let t = Terminal::with_program(&[("in1", "")]);
    t.hold();
    t.keys("./main < in1\r");
    t.shell.stop();
    settle();
    assert!(!t.is_waiting());
    assert_eq!(t.last(2), ["^C", "$"]);
    t.keys("g++ main.cpp -o other\r");
    t.shell.new_problem();
    settle();
    assert!(!t.is_waiting());
    assert_eq!(t.last(2), ["^C", "$"]);
    assert_eq!(t.run("./main"), [MISSING, "$"]);
}

#[test]
fn a_new_problem_leaves_its_files_alone() {
    let t = Terminal::open(&[]);
    t.keys("cat > out\r");
    t.keys("text\r");
    t.world.files.borrow_mut().clear();
    t.shell.new_problem();
    settle();
    assert_eq!(t.last(2), ["^C", "$"]);
    assert_eq!(t.file_names(), NO_FILES);
}
