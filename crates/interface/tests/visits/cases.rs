use browser::Kind;
use browser::stand_in::{Node, advance, count, focused, last_revealed, main_editor};
use stage::{Act, Asked, List, clang, programs, quick_compiler, says, take, takes};

use crate::visit::{TEMPLATE, Visit, enter, hit, with_class};

fn doubles(asked: &Asked) -> Act {
    Act::prints(&format!("{}\n", asked.number() * 2.0))
}

fn two_cases(expected: [&str; 2]) -> (Visit, List<Asked>) {
    let asked = programs(doubles);
    let visit = Visit::with_every_panel();
    visit.press("Add case");
    visit.fill_case(1, "2", expected[0]);
    visit.fill_case(2, "3", expected[1]);
    (visit, asked)
}

#[test]
fn running_shows_test_cases_with_the_verdict_of_each_one() {
    quick_compiler();
    let (visit, _) = two_cases(["4", "7"]);
    visit.press("Hide the right side bar");
    assert!(!visit.has("region", "Case 1"));
    hit("Ctrl+Enter");
    assert_eq!(visit.headline(), "Compiling: C++23 (Clang 21, in your\u{A0}browser)");
    assert_eq!(visit.badges(), ["Queued", "Queued"]);
    visit.wait();
    assert_eq!(visit.badges(), ["Accepted", "Wrong answer"]);
    assert!(visit.headline().starts_with("Wrong answer on case 2: 1 of 2 accepted."), "{}", visit.headline());
    let diff = visit.case(2).find("table", "Expected output beside your output");
    assert_eq!(with_class(&diff, "differs").len(), 1);
    assert!(!visit.case(1).has("table", "Expected output beside your output"));
}

#[test]
fn a_build_that_fails_shows_its_errors_in_output_which_lead_to_their_lines() {
    clang(|_| says("main.cpp:2:5: error: expected expression\nlib.h:7:1: warning: odd\n"));
    let (visit, asked) = two_cases(["", ""]);
    enter("echo 5 > lib.h");
    main_editor().types("#include \"lib.h\"\nx = ;\n");
    visit.run();
    assert!(take(&asked).is_empty());
    assert_eq!(visit.badges(), ["Compilation error"; 2]);
    assert_eq!(visit.headline(), "Compilation error: Line 2: expected\u{A0}expression");
    let output = visit.find("tabpanel", "Output2");
    let found = "Compilation failed · 1 error · 1 warningLine 2expected expressionlib.h, line 7odd";
    assert!(output.written().starts_with(found), "{}", output.written());
    output.find("button", "lib.h, line 7").click();
    assert_eq!(
        (visit.tabs(), main_editor().revealed()),
        (vec!["main.cpp".into(), "*lib.h".into()], Some((7, 1, false)))
    );
    output.find("button", "Line 2").click();
    assert_eq!((main_editor().path(), main_editor().revealed()), ("main.cpp".into(), Some((2, 1, false))));
    enter("rm lib.h");
    main_editor().revealed();
    output.find("button", "lib.h, line 7").click();
    assert_eq!((visit.tabs(), main_editor().revealed()), (vec!["*main.cpp".into()], None), "the file is gone");
}

#[test]
fn a_new_run_takes_the_place_of_the_one_before() {
    let requests = clang(|request| takes(if request.source() == "slow" { 5000.0 } else { 100.0 }));
    let (visit, asked) = two_cases(["4", "6"]);
    main_editor().types("slow");
    hit("Ctrl+Enter");
    advance(1000.0);
    main_editor().types("quick");
    hit("Ctrl+Enter");
    visit.wait();
    assert_eq!(visit.badges(), ["Accepted", "Accepted"]);
    advance(10_000.0);
    assert!(visit.headline().starts_with("Accepted: 2 of 2 accepted."));
    assert!(take(&asked).iter().all(|asked| asked.program == "quick"));
    let built: Vec<_> = take(&requests).into_iter().filter(|request| !request.is_check()).collect();
    let sources: Vec<_> = built.iter().map(stage::Request::source).filter(|source| source != TEMPLATE).collect();
    assert_eq!(sources, ["slow", "quick"]);
}

#[test]
fn nothing_runs_while_test_cases_is_off_and_turning_it_off_stops_a_run() {
    quick_compiler();
    let asked = programs(|_| Act::takes(5000.0));
    let visit = Visit::start();
    assert!(hit("Ctrl+Enter"), "the page keeps the key all the same");
    advance(1000.0);
    assert!(asked.borrow().is_empty());
    visit.turn("Test cases…");
    hit("Ctrl+Enter");
    advance(1000.0);
    assert!(!asked.borrow().is_empty() && visit.is_running());
    let stopped = count(Kind::Run).stopped;
    visit.turn("Test cases…");
    assert_eq!(count(Kind::Run).stopped, stopped + 1);
    visit.turn("Test cases…");
    assert!(visit.headline().starts_with("Stopped: 0 of 1 accepted."), "{}", visit.headline());
    hit("Ctrl+Enter");
    advance(1000.0);
    visit.press("Settings");
    visit.press("Reset to defaults: the panels and their layout");
    visit.press("Done");
    assert_eq!((visit.panels(), count(Kind::Run).stopped), (vec!["*bottom Terminal".into()], stopped + 2));
}

#[test]
fn stop_ends_a_run_and_leaves_what_it_found() {
    quick_compiler();
    programs(|asked| if asked.number() == 1.0 { doubles(asked) } else { Act::takes(60_000.0) });
    let visit = Visit::with_every_panel();
    visit.fill_case(1, "1", "2");
    visit.press("Add case");
    visit.fill_case(2, "2", "4");
    visit.press("Run all cases");
    advance(1500.0);
    assert_eq!((visit.badges(), visit.is_running()), (vec!["Accepted".into(), "Running".into()], true));
    assert_eq!(visit.headline(), "Running case 2 of 2: C++23 (Clang 21, in your\u{A0}browser)");
    visit.press("Stop");
    assert_eq!((visit.badges(), visit.is_running()), (vec!["Accepted".into(), "Stopped".into()], false));
    assert!(visit.headline().starts_with("Stopped: 1 of 2 accepted."), "{}", visit.headline());
}

#[test]
fn one_case_can_run_alone_and_the_failing_ones_again() {
    quick_compiler();
    let (visit, asked) = two_cases(["4", "7"]);
    visit.case(2).find("button", "Run").click();
    visit.wait();
    assert_eq!(take(&asked).iter().map(Asked::number).collect::<Vec<_>>(), [3.0]);
    assert_eq!(visit.badges(), ["Wrong answer"], "the other case has no verdict");
    visit.run();
    assert_eq!(take(&asked).len(), 2);
    hit("Ctrl+Shift+Enter");
    visit.wait();
    assert_eq!(take(&asked).iter().map(Asked::number).collect::<Vec<_>>(), [3.0]);
    visit.fill_case(2, "3", "6");
    hit("Ctrl+Shift+Enter");
    visit.wait();
    take(&asked);
    hit("Ctrl+Shift+Enter");
    visit.wait();
    assert_eq!(take(&asked).len(), 2, "when none fails, all of them run");
}

#[test]
fn a_new_case_scrolls_into_view_and_a_removed_one_takes_its_verdict_along() {
    quick_compiler();
    let (visit, _) = two_cases(["4", "7"]);
    assert_eq!(last_revealed(), Some(visit.case(2)));
    visit.run();
    visit.case(1).find("button", "Remove").click();
    assert_eq!((visit.badges(), visit.texts_of_case(1)), (vec!["Wrong answer".into()], ["3".into(), "7".into()]));
    assert!(!visit.has("region", "Case 2") && !visit.case(1).has("button", "Remove"), "one case always stays");
    assert!(visit.headline().starts_with("Wrong answer on case 1"));
}

#[test]
fn output_that_nothing_checked_can_become_the_expected_output() {
    quick_compiler();
    let (visit, _) = two_cases(["", ""]);
    visit.run();
    assert!(visit.headline().starts_with("Finished: 0 of 2 accepted."), "{}", visit.headline());
    let case = visit.case(2);
    case.find("button", "Use as expected output").click();
    assert_eq!(visit.texts_of_case(2), ["3", "6\n"]);
    assert_eq!(focused().map(|node| node.name()).as_deref(), Some("Use as expected output"), "the focus stays");
    visit.run();
    assert_eq!(visit.badges(), ["Ran without a check", "Accepted"]);
}

#[test]
fn a_problem_holds_twenty_cases() {
    let visit = Visit::with_every_panel();
    for _ in 0..25 {
        visit.press("Add case");
    }
    assert!(visit.has("region", "Case 20") && !visit.has("region", "Case 21"));
    let add = visit.find("button", "Add case");
    assert_eq!(add.attribute("title").as_deref(), Some("A problem can have at most 20 cases"));
    assert!(visit.find("button", "New test case").attribute("disabled").is_some());
}

fn many_lines(count: usize) -> String {
    "1 2 3\n".repeat(count)
}

#[test]
fn a_large_paste_shows_its_start_and_undo_takes_it_back() {
    let visit = Visit::with_every_panel();
    let input = |visit: &Visit| visit.case(1).find("textbox", "Input");
    input(&visit).fill("9\n");
    input(&visit).select(2, 2);
    input(&visit).paste(&many_lines(20_000));
    let group = visit.case(1).find("group", "Input");
    assert_eq!(group.find("status", "").written(), "20,001 lines, 117.2 KB");
    assert!(with_class(&group, "case-text")[0].written().contains("9\n1 2 3\n"));
    assert_eq!(focused(), Some(group.find("button", "Open in editor")));
    hit("Ctrl+z");
    assert_eq!((input(&visit).value().read(), focused()), ("9\n".into(), Some(input(&visit))));
    hit("Ctrl+z");
    assert_eq!(input(&visit).value().read(), "9\n", "there is nothing more to take back");
}

#[test]
fn a_large_case_can_be_cleared_and_edited_in_the_editor() {
    let visit = Visit::with_every_panel();
    visit.case(1).find("textbox", "Input").paste(&many_lines(20_000));
    visit.press("Open in editor");
    assert_eq!(visit.tabs(), ["main.cpp", "*Case 1 input"]);
    let editor = main_editor();
    assert_eq!((editor.language(), editor.text().len(), editor.has_focus()), ("plaintext".into(), 120_000, true));
    editor.types("5\n");
    assert_eq!(visit.texts_of_case(1), ["5\n", ""], "a text that is cut down gets its box back");
    editor.types(&many_lines(30_000));
    visit.press("Clear");
    assert_eq!((visit.texts_of_case(1), editor.text()), ([String::new(), String::new()], String::new()));
}

#[test]
fn the_tab_of_a_case_closes_without_touching_it_and_goes_with_it() {
    let (visit, _) = two_cases(["4", "7"]);
    for number in [1, 2] {
        visit.case(number).find("textbox", "Expected output").paste(&many_lines(20_000));
        visit.case(number).find("button", "Open in editor").click();
    }
    assert_eq!(visit.tabs(), ["main.cpp", "Case 1 expected output", "*Case 2 expected output"]);
    visit.tab("Case 2 expected output").focus();
    hit("Delete");
    assert_eq!(visit.tabs(), ["main.cpp", "*Case 1 expected output"]);
    assert_eq!(focused(), Some(visit.tab("Case 1 expected output")), "the keyboard stays with the tabs");
    assert!(visit.case(2).has("button", "Open in editor"));
    visit.case(1).find("button", "Remove").click();
    assert_eq!((visit.tabs(), main_editor().known()), (vec!["*main.cpp".into()], vec!["main.cpp".into()]));
}

#[test]
fn a_case_holds_eight_million_characters_and_says_when_it_is_full() {
    let visit = Visit::with_every_panel();
    visit.case(1).find("textbox", "Input").paste(&many_lines(1_500_000));
    let size = visit.case(1).find("status", "").written();
    assert!(size.ends_with(", the most a case can hold. Anything past that was left out."), "{size}");
    visit.press("Open in editor");
    let editor = main_editor();
    let full = editor.text();
    editor.types(&format!("{full}more"));
    assert_eq!(editor.text(), full, "the editor gives up what the problem doesn't keep");
}

#[test]
fn a_program_that_judges_changes_what_the_fields_are_called() {
    let visit = Visit::with_every_panel();
    let names = |visit: &Visit| -> Vec<String> { visit.case(1).with_role("textbox").iter().map(Node::name).collect() };
    let fields = |visit: &Visit| -> Vec<String> {
        visit.case(1).all().iter().filter(|node| node.tag() == "textarea").map(Node::name).collect()
    };
    assert!(names(&visit).is_empty(), "a text box has its role without an attribute");
    visit.choose("Compare output", "custom");
    assert_eq!(fields(&visit), ["Input", "Answer, for the checker as answer.txt"]);
    visit.choose("Compare output", "interactive");
    let expected = ["Input, for the interactor as input.txt", "Answer, for the interactor as answer.txt"];
    assert_eq!(fields(&visit), expected);
}
