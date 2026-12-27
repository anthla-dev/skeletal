use serde_json::{Value, json};

use crate::world::{Terminal, lines, ran};

#[test]
fn a_program_is_compiled_listed_and_run_on_a_file() {
    let source = "#include <bits/stdc++.h>\nint main() { solve(); }\n";
    let t = Terminal::open(&[("in1", "21\n")]);
    t.code(source);
    t.when("solve", |input| ran(&format!("answer {}", 2 * input.trim().parse::<i32>().unwrap())));
    assert_eq!(t.run("g++ main.cpp -o main -O2 -Wall \"-DNAME=a b\""), ["$"]);
    let request = t.body(0);
    assert_eq!((&request["source"], &request["files"]), (&json!(source), &json!([])));
    let options = &request["options"];
    assert_eq!(options["userArguments"], "-O2 -Wall '-DNAME=a b'");
    assert_eq!(options["compilerOptions"]["executorRequest"], json!(false));
    assert_eq!([&options["filters"]["binary"], &options["filters"]["execute"]], [&json!(true), &json!(false)]);
    assert_eq!(t.run("ls"), ["in1  main  main.cpp", "$"]);
    assert_eq!(t.run("./main < in1"), ["answer 42", "$"]);
    assert_eq!(t.body(1)["options"]["compilerOptions"]["executorRequest"], json!(true));
    assert_eq!(t.last_input(), "21\n");
    assert_eq!(t.run("main < in1 > out1"), ["$"]);
    assert_eq!(t.file("out1"), "answer 42\n");
    assert_eq!(t.run("ls > list"), ["$"]);
    assert_eq!(t.file("list"), "in1\nlist\nmain\nmain.cpp\nout1\n");
}

#[test]
fn a_program_keeps_to_the_version_of_gcc_that_compiled_it() {
    let t = Terminal::open(&[("in1", "1")]);
    t.run(
        "g++-13 main.cpp -o old && ./old < in1 && g++-14 main.cpp -o new && ./new < in1 && c++ main.cpp && ./old < in1",
    );
    assert_eq!(t.compilers(), ["g132", "g132", "g142", "g142", "g162", "g132"]);
}

#[test]
fn a_program_is_the_code_as_it_was_with_the_files_it_includes() {
    let source = "#include \"lib.h\"\nint main() {}\n";
    let files = [("lib.h", "#include \"deep.h\"\n"), ("deep.h", "int x;\n"), ("other.h", ""), ("in1", "big input")];
    let t = Terminal::open(&files);
    t.code(source);
    t.run("g++ main.cpp -o main");
    t.code("changed");
    t.run("./main < in1");
    let request = t.body(1);
    let sent = |(name, text)| json!({ "filename": name, "contents": text });
    assert_eq!((&request["source"], &request["files"]), (&json!(source), &json!([sent(files[0]), sent(files[1])])));
}

#[test]
fn the_terminal_says_where_the_code_goes_while_it_waits() {
    let t = Terminal::open(&[("in1", "1")]);
    t.hold();
    t.keys("g++ main.cpp -o main\r");
    assert_eq!(t.line(), "compiling main.cpp on godbolt.org…");
    t.answer();
    assert_eq!(t.last(2), ["$ g++ main.cpp -o main", "$"]);
    t.keys("./main < in1\r");
    assert_eq!(t.line(), "running on godbolt.org…");
    t.answer();
    assert_eq!(t.last(2), ["1", "$"]);
}

#[test]
fn a_build_that_fails_shows_why_and_makes_no_program() {
    let t = Terminal::open(&[]);
    t.code("broken");
    assert_eq!(t.run("g++ main.cpp -o main && echo built"), ["main.cpp:1:1: error: expected ';'", "$"]);
    let missing = "skeletal: ./main: No such file or directory (compile it first, with g++)";
    assert_eq!(t.run("./main"), [missing, "$"]);
    assert_eq!(t.run("g++ nope.cpp").len(), 2);
    assert_eq!(t.asked(), 1);
}

#[test]
fn without_a_connection_the_terminal_says_so() {
    let t = Terminal::open(&[]);
    t.world.is_offline.set(true);
    let refused =
        "skeletal: couldn't reach Compiler Explorer (godbolt.org); check your connection. Run works without it.";
    assert_eq!(t.run("g++ main.cpp -o main && echo built"), [refused, "$"]);
    assert_eq!(t.run("ls"), ["main.cpp", "$"]);
}

#[test]
fn crashes_time_outs_and_exit_codes_are_reported_and_stop_a_chain() {
    let t = Terminal::open(&[("in1", "")]);
    let ended = |code: i32, stdout: &str, stderr: &str| -> Value {
        json!({ "code": code, "didExecute": true, "stdout": lines(stdout), "stderr": lines(stderr) })
    };
    let asan = "==1==ERROR: AddressSanitizer: heap-buffer-overflow";
    let late = "Killed - execution timed out after 20s: the program was still running";
    let mut slow = ended(-1, "", &format!("\n{late}\n"));
    slow["timedOut"] = json!(true);
    let programs = [
        ("segv", ended(139, "", ""), vec!["Segmentation fault", "$"]),
        ("three", ended(3, "partial", ""), vec!["partial", "exit code 3", "$"]),
        ("asan", ended(1, "before", asan), vec!["before", asan, "exit code 1", "$"]),
        ("slow", slow, vec!["", late, "$"]),
    ];
    for (name, answer, shown) in programs {
        t.when(name, move |_| answer.clone());
        t.code(name);
        t.run(&format!("g++ main.cpp -o {name}"));
        assert_eq!(t.run(&format!("./{name} < in1 && echo no")), shown);
    }
}

#[test]
fn a_program_that_prints_too_much_keeps_what_was_sent() {
    let t = Terminal::open(&[("in1", "")]);
    let answer = json!({ "code": -1, "didExecute": true, "truncated": true, "stdout": lines("1 2 3") });
    t.when("loud", move |_| answer.clone());
    t.code("loud");
    t.run("g++ main.cpp -o loud");
    let cut = "[godbolt.org keeps only 32 KB of a program's output, so it stopped the program there]";
    assert_eq!(t.run("./loud < in1 > out1 && echo no"), [cut, "$"]);
    assert_eq!(t.file("out1"), "1 2 3\n");
}

#[test]
fn a_program_that_was_not_run_shows_why() {
    let t = Terminal::with_program(&[("in1", "")]);
    let build = json!({ "code": 1, "stderr": lines("main.cpp: compilation timed out") });
    let answer = json!({ "code": -1, "stderr": lines("Build failed"), "buildResult": build });
    t.when("main", move |_| answer.clone());
    assert_eq!(t.run("./main < in1 && echo no"), ["main.cpp: compilation timed out", "Build failed", "$"]);
}

#[test]
fn the_time_of_a_program_is_the_one_measured_there() {
    let t = Terminal::with_program(&[("in1", "")]);
    assert_eq!(t.run("time ./main < in1"), ["real 12 ms", "$"]);
    t.when("main", |_| json!({ "code": 0, "didExecute": true, "execTime": 1234 }));
    assert_eq!(t.run("time ./main < in1"), ["real 1.23 s", "$"]);
}
