use std::rc::Rc;

use browser::Answer;
use browser::stand_in::{finish, serve};
use judge::{Checker, Verdict};
use problem::Problem;
use serde_json::{Value, json};
use services::{CaseResult, Services, ask_explorer};
use source::Standard;
use stage::{Act, List, clang, programs, says, take, takes};

use crate::setup::{cases, problem, with_checker, with_files};

const SOURCE: &str = "#include \"lib.h\"\nint main() {}\n";

fn asks(said: Option<Answer>) -> List<(String, Value)> {
    let asked = List::default();
    let noted = Rc::clone(&asked);
    serve(move |url, body| {
        noted.borrow_mut().push((url, serde_json::from_str(&body).unwrap()));
        let said = said.clone();
        async move { said }
    });
    asked
}

fn answers(said: &Value) -> List<(String, Value)> {
    asks(Some(Answer { status: 200, retry_after: None, text: said.to_string() }))
}

fn printed(text: &str, code: i32) -> Value {
    let lines: Vec<_> = text.lines().map(|line| json!({ "text": line })).collect();
    json!({ "code": code, "stdout": lines, "stderr": [], "didExecute": true, "execTime": 15 })
}

fn ask(problem: &Problem, expected: &str) -> CaseResult {
    finish(Services::default().ask_gcc(problem, &cases(&[("1 2\n", expected)])[0]))
}

#[test]
fn gcc_gets_the_code_the_files_it_includes_and_one_input_in_the_version_for_the_standard() {
    let asked = answers(&printed("3", 0));
    let own = with_files(problem(SOURCE), &[("lib.h", "#pragma once\n"), ("in1", "mine")]);
    let result = ask(&own, "3");
    assert_eq!(result.outcome.verdict, Verdict::Accepted);
    assert_eq!((result.outcome.time_ms, result.outcome.stdout.as_deref()), (Some(15.0), Some("3\n")));
    ask(&Problem { std: Standard::Cpp20, ..own }, "3");
    let asked = take(&asked);
    let urls: Vec<_> = asked.iter().map(|(url, _)| url.as_str()).collect();
    let url = |compiler: &str| format!("https://godbolt.org/api/compiler/{compiler}/compile");
    assert_eq!(urls, [url("g142"), url("g132")]);
    let body = &asked[0].1;
    assert_eq!(body["source"], SOURCE);
    assert_eq!(body["files"], json!([{ "filename": "lib.h", "contents": "#pragma once\n" }]));
    assert_eq!(body["options"]["userArguments"], "-std=c++23 -O2 -DONLINE_JUDGE");
    assert_eq!(body["options"]["executeParameters"]["stdin"], "1 2\n");
}

#[test]
fn a_checker_decides_in_this_browser() {
    let custom = |checker: &str| {
        let own = with_checker(problem(SOURCE), Checker::Custom);
        if checker.is_empty() { own } else { with_files(own, &[("checker.cpp", checker)]) }
    };
    clang(|request| if request.source() == "broken" { says("checker.cpp:1:1: error: no\n") } else { takes(100.0) });
    let asked = programs(|_| Act { stderr: "not this one".into(), ..Act::ends(judge::End::Exited(1)) });
    answers(&printed("7", 0));
    let result = ask(&custom("checks"), "");
    let message = result.outcome.check_message.as_deref();
    assert_eq!((result.outcome.verdict, message), (Verdict::WrongAnswer, Some("not this one")));
    assert_eq!((result.outcome.stdout.as_deref(), result.outcome.time_ms), (Some("7\n"), Some(15.0)));
    let run = asked.borrow()[0].clone();
    assert_eq!(run.job.args, ["input.txt", "output.txt", "answer.txt"]);
    assert_eq!((run.program.as_str(), run.files), ("checks", vec!["1 2\n".into(), "7\n".into(), String::new()]));

    let reason = |own: &Problem| {
        let outcome = ask(own, "").outcome;
        assert_eq!(outcome.verdict, Verdict::JudgeError);
        outcome.reason
    };
    assert_eq!(reason(&custom("broken")), "checker.cpp did not compile: checker.cpp:1:1: error: no");
    let missing =
        "a problem with many right answers needs a file named checker.cpp; Settings can make one, below Compare output";
    assert_eq!(reason(&custom("")), missing);
}

#[test]
fn a_refusal_or_silence_is_no_verdict_about_the_program() {
    let refusal = |status, retry_after: Option<&str>| {
        let retry_after = retry_after.map(String::from);
        asks(Some(Answer { status, retry_after, text: String::new() }));
        let outcome = ask(&problem(SOURCE), "3").outcome;
        assert_eq!((outcome.verdict, outcome.stdout), (Verdict::JudgeError, None));
        outcome.reason
    };
    assert_eq!(refusal(429, Some("7")), "Compiler Explorer (godbolt.org) is busy; try again in 7 s");
    assert!(refusal(502, None).contains("godbolt.org"));
    asks(None);
    let reply = finish(ask_explorer("g142", "{}"));
    assert_eq!(reply, explorer::Reply::Unreachable);
    assert_eq!(ask(&problem(SOURCE), "3").outcome.verdict, Verdict::JudgeError);
}
