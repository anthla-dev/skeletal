use std::rc::Rc;

use browser::Answer;
use browser::stand_in::{focused, has_screen, lose_screens, main_editor, run_on, screen, serve, settle};
use serde_json::{Value, json};
use stage::{List, take};

use crate::visit::{TEMPLATE, Visit, enter, hit, printed};

const COMMAND: &str = "g++ -std=c++20 -O2 -Wall -Wextra -Wshadow -DLOCAL -D_GLIBCXX_DEBUG \
                       -fsanitize=address,undefined -g main.cpp -o main";

fn compiler_explorer() -> List<Value> {
    let asked = List::default();
    let noted = Rc::clone(&asked);
    serve(move |_, body| {
        noted.borrow_mut().push(serde_json::from_str(&body).unwrap());
        async { Some(Answer { status: 200, retry_after: None, text: json!({ "code": 0 }).to_string() }) }
    });
    asked
}

#[test]
fn the_terminal_reads_and_writes_the_files_of_the_problem() {
    let visit = Visit::start();
    enter("echo 5 > out1");
    enter("cat out1 main.cpp");
    assert!(printed().contains("5\n#include <bits/stdc++.h>\n"), "{}", printed());
    enter("code out1");
    assert_eq!((visit.tabs(), main_editor().text()), (vec!["main.cpp".into(), "*out1".into()], "5\n".into()));
    main_editor().types("6\n");
    screen().clear();
    enter("cat out1");
    assert!(printed().contains("6\n"), "{}", printed());
    enter("rm out1");
    assert_eq!(visit.tabs(), ["*main.cpp"]);
}

#[test]
fn the_command_from_settings_is_typed_and_waits_for_enter() {
    let asked = compiler_explorer();
    let visit = Visit::with_every_panel();
    visit.press("Hide the bottom panel");
    assert!(hit("Ctrl+Shift+B"));
    assert!(printed().ends_with(COMMAND) && screen().has_focus(), "{}", printed());
    assert_eq!(asked.borrow().len(), 0);
    screen().types("\r");
    settle();
    let sent = take(&asked).remove(0);
    assert_eq!(sent["source"], TEMPLATE);
    assert!(sent["options"]["userArguments"].as_str().unwrap().starts_with("-std=c++20 -O2 -Wall"), "{sent}");

    visit.press("Settings");
    let command = visit.find("textbox", "g++ command");
    assert_eq!(command.value().read().replace('\n', " "), COMMAND);
    command.fill("g++ main.cpp\n-o main");
    visit.press("Done");
    screen().clear();
    visit.press("Type your g++ command");
    assert!(printed().ends_with("g++ main.cpp -o main"), "{}", printed());
}

#[test]
fn the_button_for_the_first_input_works_once_there_is_one() {
    let visit = Visit::start();
    let test = visit.find("button", "Test in1");
    assert_eq!(test.attribute("title").as_deref(), Some("Add in1 first, with + beside main.cpp"));
    assert!(test.attribute("disabled").is_some());
    enter("echo 5 > in1");
    visit.press("Test in1");
    assert!(printed().ends_with("./main < in1") && screen().has_focus(), "{}", printed());
    visit.press("Clear the terminal");
    assert!(!printed().contains("echo 5"));
}

#[test]
fn a_new_problem_leaves_the_programs_of_the_old_one_behind() {
    compiler_explorer();
    let visit = Visit::start();
    enter("g++ main.cpp -o main");
    enter("ls");
    assert!(printed().contains("main.cpp"));
    screen().clear();
    visit.press("New problem");
    enter("./main");
    assert!(printed().contains("./main: No such file"), "{}", printed());
}

#[test]
fn a_terminal_that_does_not_load_leaves_the_rest_of_the_page_alone() {
    lose_screens(true);
    let visit = Visit::with_every_panel();
    hit("Ctrl+Shift+B");
    visit.press("Clear the terminal");
    assert!(!has_screen() && visit.has("region", "Case 1"));
}

#[test]
fn a_mac_is_told_about_its_own_keys() {
    run_on("MacIntel");
    let visit = Visit::with_every_panel();
    assert!(visit.headline().ends_with("⌘+Shift+Enter reruns the ones that\u{A0}failed."), "{}", visit.headline());
    assert!(visit.attribute("style").unwrap().contains("Menlo"));
    assert_eq!(screen().font_size(), 12);
    assert!(hit("Meta+Shift+B") && focused().is_some());
}
