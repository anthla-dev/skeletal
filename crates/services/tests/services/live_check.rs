use std::rc::Rc;

use browser::Kind;
use browser::stand_in::{advance, count, settle, texts_read};
use common::limits::LIMITS;
use problem::Problem;
use services::{CodeHelp, HelpEvent, Services, Wishes};
use source::{Diagnostic, Severity, Standard};
use stage::{Clang, List, Request, clang, says, take, takes};

use crate::setup::{problem, with_files};

const PAUSE_MS: f64 = LIMITS.check_pause_ms as f64;
const ONLY_SQUIGGLES: Wishes = Wishes { clangd: false, squiggles: true };

fn error(line: u32) -> Clang {
    says(&format!("main.cpp:{line}:5: error: expected expression\n"))
}

fn help() -> (CodeHelp, List<Vec<u32>>) {
    let shown: List<Vec<u32>> = List::default();
    let noted = Rc::clone(&shown);
    let help = Services::default().help(problem(""), move |event| {
        if let HelpEvent::Diagnostics(found) = event {
            noted.borrow_mut().push(found.iter().map(|found| found.line).collect());
        }
    });
    help.follow(ONLY_SQUIGGLES);
    settle();
    (help, shown)
}

fn sources(asked: &List<Request>) -> Vec<String> {
    asked.borrow().iter().map(Request::source).collect()
}

#[test]
fn a_check_waits_for_a_pause_in_typing_and_takes_only_the_latest_code() {
    let asked = clang(|_| error(3));
    let (help, shown) = help();
    help.edited(problem("a"));
    advance(PAUSE_MS - 100.0);
    help.edited(problem("ab"));
    advance(PAUSE_MS - 100.0);
    assert!(asked.borrow().is_empty());
    advance(100.0);
    assert_eq!(sources(&asked), ["ab"]);
    assert!(asked.borrow()[0].is_check());
    advance(PAUSE_MS);
    assert_eq!(take(&shown), [[3]]);
}

#[test]
fn a_result_for_code_that_changed_meanwhile_is_dropped_and_the_code_is_checked_again() {
    let asked = clang(|request| if request.source() == "a" { Clang { ms: 2000.0, ..error(1) } } else { says("") });
    let (help, shown) = help();
    help.edited(problem("a"));
    advance(PAUSE_MS);
    help.edited(problem("ab"));
    advance(1999.0);
    assert_eq!(sources(&asked), ["a"]);
    advance(1.0);
    assert!(shown.borrow().is_empty());
    advance(2000.0 + PAUSE_MS);
    assert_eq!(sources(&asked), ["a", "ab"]);
    assert_eq!(take(&shown), [Vec::<u32>::new()]);
}

#[test]
fn the_next_check_waits_as_long_as_the_last_one_took() {
    let asked = clang(|_| takes(3000.0));
    let (help, _) = help();
    help.edited(problem("a"));
    advance(PAUSE_MS + 3000.0);
    help.edited(problem("b"));
    advance(2999.0);
    assert_eq!(sources(&asked), ["a"]);
    advance(1.0);
    assert_eq!(sources(&asked), ["a", "b"]);
}

#[test]
fn typing_reads_no_text_before_there_is_a_pause() {
    let asked = clang(|_| takes(100.0));
    let (help, _) = help();
    let read_before = texts_read();
    for source in ["a", "ab", "abc"] {
        help.edited(with_files(problem(source), &[("a.h", "int a;")]));
        settle();
    }
    assert_eq!(texts_read(), read_before);
    advance(PAUSE_MS);
    assert_eq!((texts_read(), sources(&asked)), (read_before + 1, vec!["abc".into()]));
}

#[test]
fn a_change_in_a_file_that_is_not_included_starts_no_check_and_hides_no_marks() {
    let asked = clang(|_| error(1));
    let (help, shown) = help();
    let with_input = |input: &str| with_files(problem("a"), &[("input.txt", input)]);
    help.edited(with_input("1"));
    advance(PAUSE_MS);
    help.edited(with_input("1 2"));
    advance(PAUSE_MS * 4.0);
    assert_eq!(sources(&asked), ["a"]);
    assert_eq!(take(&shown), [[1]]);
}

#[test]
fn a_new_standard_alone_is_checked_too() {
    let asked = clang(|_| takes(100.0));
    let (help, _) = help();
    help.edited(problem("a"));
    advance(PAUSE_MS);
    help.edited(Problem { std: Standard::Cpp20, ..problem("a") });
    advance(PAUSE_MS + 100.0);
    let standards: Vec<_> = asked.borrow().iter().map(|request| request.program().code.std).collect();
    assert_eq!(standards, [Standard::Cpp23, Standard::Cpp20]);
}

#[test]
fn nothing_is_checked_or_shown_during_a_run_and_the_check_catches_up_afterwards() {
    let asked = clang(|_| error(1));
    let (help, shown) = help();
    help.edited(problem("a"));
    advance(PAUSE_MS);
    help.hold(true);
    help.edited(problem("ab"));
    advance(PAUSE_MS * 10.0);
    assert_eq!(sources(&asked), ["a"]);
    assert!(shown.borrow().is_empty());
    help.hold(false);
    advance(PAUSE_MS + 100.0);
    assert_eq!(sources(&asked), ["a", "ab"]);
    assert_eq!(take(&shown), [[1]]);
}

#[test]
fn code_that_a_run_has_compiled_is_not_checked_again() {
    let asked = clang(|_| takes(100.0));
    let (help, shown) = help();
    help.edited(problem("a"));
    let warning = Diagnostic {
        file: None,
        line: 7,
        column: 1,
        end_line: None,
        end_column: None,
        severity: Severity::Warning,
        message: "unused".into(),
    };
    help.built(&problem("old"), vec![warning.clone()]);
    assert!(shown.borrow().is_empty());
    help.built(&problem("a"), vec![warning]);
    advance(PAUSE_MS * 4.0);
    assert!(asked.borrow().is_empty());
    assert_eq!(take(&shown), [[7]]);
}

#[test]
fn nothing_is_checked_while_the_marks_are_off_and_the_current_code_is_once_they_are_on() {
    let asked = clang(|_| takes(100.0));
    let (help, _) = help();
    help.follow(Wishes { squiggles: false, ..ONLY_SQUIGGLES });
    help.edited(problem("a"));
    advance(PAUSE_MS * 4.0);
    assert!(asked.borrow().is_empty());
    help.follow(ONLY_SQUIGGLES);
    advance(PAUSE_MS);
    assert_eq!(sources(&asked), ["a"]);
}

#[test]
fn the_old_marks_stay_when_the_compiler_fails() {
    let asked = clang(|_| Clang { reason: Some("the compiler ran out of memory".into()), ..takes(100.0) });
    let (help, shown) = help();
    help.edited(problem("a"));
    advance(PAUSE_MS * 10.0);
    assert_eq!(sources(&asked), ["a"]);
    assert!(shown.borrow().is_empty());
}

#[test]
fn checking_ends_with_the_help() {
    let asked = clang(|_| takes(100.0));
    let (help, _) = help();
    help.edited(problem("a"));
    advance(PAUSE_MS);
    drop(help);
    settle();
    assert_eq!(count(Kind::Compile).stopped, 1);
    advance(PAUSE_MS * 4.0);
    assert_eq!(sources(&asked), ["a"]);
}
