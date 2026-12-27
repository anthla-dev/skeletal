use std::rc::Rc;

use browser::stand_in::{Node, main_editor, serve, settle};
use browser::{Answer, sleep};
use serde_json::{Value, json};
use stage::{Act, List, programs, quick_compiler};

use crate::visit::{Change, Visit, enter, with_class};

const ANSWER_MS: f64 = 1000.0;

fn gcc(prints: &'static str) -> List<Value> {
    let asked = List::default();
    let noted = Rc::clone(&asked);
    serve(move |_, body| {
        noted.borrow_mut().push(serde_json::from_str(&body).unwrap());
        async move {
            sleep(ANSWER_MS).await;
            let said = json!({ "code": 0, "stdout": [{ "text": prints }], "didExecute": true, "execTime": 15 });
            Some(Answer { status: 200, retry_after: None, text: said.to_string() })
        }
    });
    asked
}

fn judged() -> Visit {
    quick_compiler();
    programs(|_| Act::prints("3\n"));
    let visit = Visit::with_every_panel();
    enter("echo 5 > lib.h");
    main_editor().types("#include \"lib.h\"\nint main() {}\n");
    visit.fill_case(1, "1 2\n", "3");
    visit.run();
    visit
}

fn opinion(visit: &Visit) -> Node {
    visit.case(1).find("group", "GCC 14.2 on Compiler Explorer")
}

fn ask(visit: &Visit) {
    opinion(visit).find("button", "Check with GCC 14.2").click();
    settle();
}

fn badges(visit: &Visit) -> Vec<String> {
    with_class(&opinion(visit), "badge").iter().map(Node::written).collect()
}

#[test]
fn gcc_is_asked_about_one_case_and_its_answer_shows_beside_the_verdict() {
    let asked = gcc("3");
    let visit = judged();
    assert!(asked.borrow().is_empty() && badges(&visit).is_empty(), "nothing is sent before one asks for it");
    ask(&visit);
    assert_eq!(asked.borrow()[0]["options"]["executeParameters"]["stdin"], "1 2\n");
    assert_eq!(badges(&visit), ["Running on godbolt.org"]);
    browser::stand_in::advance(ANSWER_MS);
    assert_eq!((badges(&visit), visit.badges()), (vec!["Accepted".into()], vec!["Accepted".into()]));
    assert!(opinion(&visit).written().starts_with("GCC 14.2Accepted15 msCheck again"));
}

#[test]
fn an_answer_is_forgotten_once_it_would_be_about_something_else() {
    let changes: [Change; 6] = [
        ("the code", |_| main_editor().types("int main() { return 0; }\n")),
        ("the standard", |visit| visit.find("combobox", "C++ standard").choose("c++20")),
        ("the time limit", |visit| visit.fill("Time limit", "500")),
        ("a file", |_| enter("echo 6 > lib.h")),
        ("the check", |visit| visit.choose("Compare output", "lines")),
        ("the input", |visit| visit.case(1).find("textbox", "Input").fill("5 5\n")),
    ];
    gcc("4");
    for (what, change) in changes {
        for wait_ms in [0.0, ANSWER_MS] {
            let visit = judged();
            ask(&visit);
            browser::stand_in::advance(wait_ms);
            visit.find("textbox", "Problem name").fill("A. Sum");
            visit.fill("Memory limit", "64");
            let said = if wait_ms > 0.0 { "Wrong answer" } else { "Running on godbolt.org" };
            assert_eq!(badges(&visit), [said], "a name and the memory change nothing");
            change(&visit);
            let left = with_class(&visit, "gcc").iter().map(Node::written).collect::<String>();
            assert!(!left.contains(said), "{what} changed, but there is still {left}");
            visit.remove();
        }
    }
}

#[test]
fn a_question_can_be_taken_back_and_asked_again() {
    let asked = gcc("3");
    let visit = judged();
    ask(&visit);
    opinion(&visit).find("button", "Cancel").click();
    browser::stand_in::advance(2.0 * ANSWER_MS);
    assert_eq!(badges(&visit), Vec::<String>::new());
    ask(&visit);
    browser::stand_in::advance(ANSWER_MS);
    opinion(&visit).find("button", "Check again").click();
    assert_eq!(badges(&visit), ["Running on godbolt.org"]);
    browser::stand_in::advance(ANSWER_MS);
    assert_eq!((badges(&visit), asked.borrow().len()), (vec!["Accepted".into()], 3));
}

#[test]
fn an_interactive_problem_has_no_such_button() {
    let visit = judged();
    visit.choose("Compare output", "interactive");
    assert!(with_class(&visit, "gcc").is_empty() && visit.badges() == ["Accepted"]);
}
