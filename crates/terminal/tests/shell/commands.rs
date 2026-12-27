use browser::stand_in::advance;
use common::limits::LIMITS;

use crate::world::{COMPILE, NO_FILES, Terminal};

#[test]
fn it_starts_with_a_hint_at_the_prompt_and_echoes() {
    let t = Terminal::open(&[]);
    assert_eq!(t.lines(), ["$ type help to see the commands"]);
    assert_eq!(t.run("echo hello   world"), ["hello world", "$"]);
    assert_eq!(t.run("echo -n no newline"), ["no newline", "$"]);
}

#[test]
fn files_are_written_appended_to_and_read() {
    let t = Terminal::open(&[("in1", "3\n")]);
    t.run("echo one > out");
    t.run("echo two >> out");
    assert_eq!(t.file("out"), "one\ntwo\n");
    assert_eq!(t.run("cat in1 out"), ["3", "one", "two", "$"]);
    assert_eq!(t.run("cat < in1"), ["3", "$"]);
    assert_eq!(t.run("cat main.cpp"), ["int main() {}", "$"]);
    assert_eq!(t.run("cat nope"), ["cat: nope: No such file or directory", "$"]);
}

#[test]
fn a_command_after_and_runs_only_when_the_last_one_worked_and_one_after_a_semicolon_always() {
    let t = Terminal::open(&[]);
    assert_eq!(t.run("echo a && echo b"), ["a", "b", "$"]);
    let shown = t.run("cat nope && echo skipped; echo after");
    assert_eq!(shown, ["cat: nope: No such file or directory", "after", "$"]);
    assert_eq!(t.run("echo a |"), ["skeletal: pipes aren’t supported here; use < and > with files", "$"]);
}

#[test]
fn the_editor_s_code_and_odd_names_are_safe_from_a_redirect() {
    let t = Terminal::open(&[]);
    let refused = ["skeletal: main.cpp is the editor's code and can't be written here", "$"];
    assert_eq!(t.run("echo x > main.cpp"), refused);
    assert_eq!(t.run("echo x > a.out < missing"), ["skeletal: missing: No such file or directory", "$"]);
    assert_eq!(t.run("echo x > a/b"), ["skeletal: a/b: can't create a file with that name", "$"]);
    assert_eq!(t.file_names(), NO_FILES);
}

#[test]
fn files_are_removed_and_a_missing_one_is_named() {
    let t = Terminal::open(&[("in1", "1"), ("in2", "2")]);
    assert_eq!(t.run("rm in1 ./in2"), ["$"]);
    assert_eq!(t.file_names(), NO_FILES);
    assert_eq!(t.run("rm nope"), ["rm: cannot remove 'nope': No such file or directory", "$"]);
    assert_eq!(t.run("rm -f nope && echo fine"), ["fine", "$"]);
    assert_eq!(t.run("rm main.cpp"), ["rm: main.cpp is the editor's code and can't be removed", "$"]);
}

#[test]
fn files_open_in_the_editor_and_are_made_when_needed() {
    let t = Terminal::open(&[("in1", "1")]);
    t.run("code in1 in2 main.cpp");
    assert_eq!(*t.world.opened.borrow(), ["in1", "in2", "main.cpp"]);
    assert_eq!((t.file("in1"), t.file("in2")), ("1".into(), String::new()));
    assert_eq!(t.run("code"), ["code: name a file to open, like code in1", "$"]);
    t.run("g++ main.cpp -o sol");
    assert_eq!(t.run("code sol"), ["code: sol is a compiled program, not a text file", "$"]);
}

#[test]
fn an_unknown_command_is_explained() {
    let t = Terminal::open(&[("in1", "1")]);
    assert_eq!(t.run("python3"), ["python3: command not found (type help to see the commands)", "$"]);
    assert_eq!(t.run("./in1"), ["skeletal: ./in1: Permission denied", "$"]);
    let missing = "skeletal: ./nope: No such file or directory (compile it first, with g++)";
    assert_eq!(t.run("./nope"), [missing, "$"]);
    t.run("g++ main.cpp -o a");
    t.run("g++ main.cpp -o b");
    assert_eq!(t.run("sol"), ["sol: command not found (your compiled programs are ./a, ./b)", "$"]);
    let missing = "skeletal: ./sol: No such file or directory (your compiled programs are ./a, ./b)";
    assert_eq!(t.run("./sol"), [missing, "$"]);
}

#[test]
fn very_long_output_is_cut_off_in_the_terminal_but_not_in_a_file() {
    let big = "x".repeat(LIMITS.terminal_chars as usize + 10);
    let t = Terminal::open(&[("big", &big)]);
    let shown = t.run("cat big");
    assert_eq!(shown[0].len(), LIMITS.terminal_chars as usize);
    assert_eq!(shown[1], "[output cut off after 2 MB in the terminal; use > FILE to keep all of it]");
    t.run("cat big > copy");
    assert_eq!(t.file("copy").len(), big.len());
}

#[test]
fn a_file_holds_what_fits_and_says_so() {
    let t = Terminal::open(&[("out", "123456789012345")]);
    t.world.most_chars.set(20);
    let shown = t.run("echo abcdefgh >> out");
    assert_eq!(shown, ["[out was cut off at 0.0 MB: files can hold 32 MB in all]", "$"]);
    assert_eq!(t.file("out"), "123456789012345abcde");
}

#[test]
fn new_files_past_the_limit_are_turned_down() {
    let names: Vec<_> = (0..LIMITS.max_files).map(|n| format!("f{n}")).collect();
    let files: Vec<_> = names.iter().map(|name| (name.as_str(), "")).collect();
    let t = Terminal::open(&files);
    let refused = format!("too many files (at most {}); rm some first", LIMITS.max_files);
    assert_eq!(t.run("echo x > extra"), [&format!("skeletal: extra: {refused}"), "$"]);
    assert_eq!(t.run("code extra"), [&format!("code: extra: {refused}"), "$"]);
    assert_eq!(t.run("echo x > f0 && cat f0"), ["x", "$"]);
}

#[test]
fn the_time_of_a_command_that_is_not_a_program_is_measured() {
    let t = Terminal::open(&[]);
    t.keys("time cat\r");
    advance(1125.0);
    t.keys("x\r\x04");
    assert_eq!(t.last(4), ["x", "x", "real 1.13 s", "$"]);
    assert_eq!(t.run("time"), ["$"]);
}

#[test]
fn a_call_from_inside_a_call_waits_its_turn() {
    let t = Terminal::open(&[]);
    t.world.types_when_a_file_opens.set("echo typed from inside\r");
    let shown = t.run("code in1 && echo after");
    assert_eq!(shown, ["after", "$ echo typed from inside", "typed from inside", "$"]);
}

#[test]
fn help_shows_the_compile_command_and_its_shortcut() {
    let t = Terminal::open(&[]);
    let shown = t.run("help");
    assert!(shown[0].contains("Ctrl+Shift+B"), "{}", shown[0]);
    assert_eq!(shown[1], format!("  {COMPILE}"));
}
