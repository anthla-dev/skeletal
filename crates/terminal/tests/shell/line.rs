use common::limits::LIMITS;
use proptest::prelude::*;

use crate::world::Terminal;

const HINT: &str = "$ type help to see the commands";

#[test]
fn the_arrow_keys_walk_through_earlier_commands() {
    let t = Terminal::open(&[]);
    for command in ["echo 0", "echo 1", "echo 1", "   ", "echo 2"] {
        t.run(command);
    }
    t.keys("draft");
    t.keys("\x1b[A");
    assert_eq!(t.line(), "$ echo 2");
    t.keys("\x1b[A\x1b[A");
    assert_eq!(t.line(), "$ echo 0");
    t.keys("\x1b[A");
    assert_eq!(t.line(), "$ echo 0");
    t.keys("\x1b[B\x1b[B\x1b[B");
    assert_eq!(t.line(), "$ draft");
}

#[test]
fn the_line_is_edited_with_the_usual_keys() {
    let t = Terminal::open(&[]);
    t.keys("echo abc");
    t.keys("\x1b[D\x7f");
    assert_eq!((t.line().as_str(), t.column()), ("$ echo ac", 8));
    t.keys("\x01X");
    assert_eq!(t.line(), "$ Xecho ac");
    t.keys("\x05 def\x17");
    assert_eq!(t.line(), "$ Xecho ac");
    t.keys("\x01\x0b");
    assert_eq!(t.line(), HINT);
    t.keys("one two\x15");
    assert_eq!(t.line(), HINT);
    assert_eq!(t.run("echo ok"), ["ok", "$"]);
}

#[test]
fn home_end_delete_and_word_keys_work_several_at_a_time() {
    let t = Terminal::open(&[]);
    t.keys("one two three");
    t.keys("\x1bOH\x1b[3~");
    assert_eq!((t.line().as_str(), t.column()), ("$ ne two three", 2));
    t.keys("\x1bOF\x1bb\x1bb");
    assert_eq!(t.column(), 5);
    t.keys("\x1bf");
    assert_eq!(t.column(), 8);
    t.keys("\x1b[1;5C\x0b");
    assert_eq!((t.line().as_str(), t.column()), ("$ ne two three", 14));
    t.keys("\x1b[H\x1b[C\x04");
    assert_eq!(t.line(), "$ n two three");
}

#[test]
fn a_paste_too_long_for_a_command_is_turned_down() {
    let t = Terminal::open(&[]);
    t.keys("echo ");
    t.keys(&"x".repeat(LIMITS.command_chars as usize));
    let refused = "[that paste is 16 KB, too long for a command (16 KB at most), so it was left out; \
                   for a big input, paste it into a file tab, then run ./main < in1]";
    assert_eq!(t.last(2), [refused, "$ echo"]);
}

#[test]
fn tab_completes_commands_files_and_programs_and_lists_several_choices() {
    let t = Terminal::open(&[("in1", ""), ("in2", "")]);
    t.keys("ec\t");
    assert_eq!(t.line(), "$ echo");
    t.keys("\x15cat i\t");
    assert_eq!(t.line(), "$ cat in");
    t.keys("\t");
    assert_eq!(t.last(2), ["in1  in2", "$ cat in"]);
    t.keys("\x15");
    t.run("g++ main.cpp -o main");
    t.keys("./m\t");
    assert_eq!(t.line(), "$ ./main");
}

proptest! {
    #[test]
    fn whatever_happens_a_new_line_can_always_be_typed(
        steps in prop::collection::vec((0..9u8, "(echo |cat |\\./main|g\\+\\+ main\\.cpp|< in1|> out|&&|;| |[a-z\"'\\\\\r\t\\x03\\x04\\x0c\\x15\\x17\\x7f]|\\x1b\\[[ABCDHF]){0,8}"), 0..25)
    ) {
        let t = Terminal::open(&[("in1", "1\n")]);
        t.hold();
        for (step, keys) in steps {
            match step {
                0 => t.shell.stop(),
                1 => t.shell.new_problem(),
                2 => t.shell.clear(),
                3 => t.shell.type_compile_command(),
                4 => t.shell.type_test_command(),
                5 | 6 => t.answer(),
                _ => t.keys(&keys),
            }
        }
        t.keys("\x03\x03\x03");
        prop_assert_eq!(t.run("echo still here"), ["still here", "$"]);
    }
}
