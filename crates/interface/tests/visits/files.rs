use browser::stand_in::{answer, focused, main_editor, press, said};

use crate::visit::{Visit, enter, hit, with_class};

fn new_file(visit: &Visit) {
    visit.find("tablist", "Open files").parent().unwrap().find("button", "New file").click();
}

fn with_explorer() -> Visit {
    let visit = Visit::with_every_panel();
    visit.find("tab", "Explorer").click();
    visit
}

#[test]
fn new_files_get_the_next_free_name_a_tab_and_the_keyboard() {
    let visit = with_explorer();
    visit.find("region", "Left side bar").find("button", "New file").click();
    new_file(&visit);
    assert_eq!(
        (visit.tabs(), visit.files()),
        (vec!["main.cpp".into(), "in1".into(), "*in2".into()], vec!["main.cpp".into(), "in1".into(), "in2".into()])
    );
    let editor = main_editor();
    assert_eq!((editor.path(), editor.language(), editor.has_focus()), ("in2".into(), "plaintext".into(), true));
    editor.types("5\n");
    visit.tab("in1").click();
    assert_eq!((editor.path(), editor.text()), ("in1".into(), String::new()));
    visit.tab("in2").click();
    assert_eq!(editor.text(), "5\n");
}

#[test]
fn a_file_is_renamed_in_its_tab_or_in_the_explorer_but_never_to_a_name_that_is_taken() {
    let visit = with_explorer();
    new_file(&visit);
    new_file(&visit);
    let field = || visit.find("textbox", "New name for in1");
    visit.tab("in1").focus();
    hit("F2");
    assert_eq!((focused(), field().selection()), (Some(field()), (0, 3)));
    field().fill("in2");
    assert_eq!(visit.find("alert", "").written(), "in2 already exists");
    hit("Enter");
    assert!(visit.has("textbox", "New name for in1"), "Enter doesn't take a name that can't be used");
    field().fill(" sample ");
    hit("Enter");
    assert_eq!(visit.tabs(), ["main.cpp", "sample", "*in2"]);

    visit.press("Rename sample");
    visit.find("textbox", "New name for sample").fill("gone");
    hit("Escape");
    assert_eq!(visit.files(), ["main.cpp", "in2", "sample"]);
    visit.press("Rename sample");
    visit.find("textbox", "New name for sample").fill("other.cpp");
    visit.find("textbox", "Problem name").click();
    assert_eq!(visit.files(), ["main.cpp", "in2", "other.cpp"], "leaving the field keeps the name");
    visit.tab("other.cpp").click();
    assert_eq!(main_editor().language(), "skeletal-cpp");
}

#[test]
fn deleting_a_file_asks_only_when_there_is_something_in_it() {
    let visit = with_explorer();
    new_file(&visit);
    new_file(&visit);
    main_editor().types("5\n");
    visit.press("Delete in1");
    assert_eq!((visit.tabs(), said()), (vec!["main.cpp".into(), "*in2".into()], Vec::<String>::new()));
    answer(false);
    visit.press("Delete in2");
    assert_eq!(
        (visit.files(), said()),
        (vec!["main.cpp".into(), "in2".into()], vec!["Delete in2? It can't be brought back.".into()])
    );
    answer(true);
    visit.tab("in2").focus();
    hit("Delete");
    assert_eq!((visit.tabs(), focused()), (vec!["*main.cpp".into()], Some(visit.tab("main.cpp"))));
    assert_eq!(main_editor().known(), ["main.cpp"]);
}

#[test]
fn a_middle_click_or_the_cross_closes_a_tab() {
    let visit = Visit::start();
    new_file(&visit);
    new_file(&visit);
    let middle = browser::stand_in::Details { button: 1, ..Default::default() };
    visit.tab("in1").happens("mousedown", middle.clone());
    assert_eq!(visit.tabs(), ["main.cpp", "*in2"]);
    visit.tab("main.cpp").happens("mousedown", middle);
    with_class(&visit.tab("in2"), "tab-close")[0].click();
    assert_eq!(visit.tabs(), ["*main.cpp"]);
}

#[test]
fn every_file_has_a_tab_while_the_explorer_is_off() {
    let visit = Visit::start();
    for name in ["out1", "out2", "out3"] {
        enter(&format!("echo 5 > {name}"));
    }
    visit.tab("out2").click();
    assert_eq!(visit.tabs(), ["main.cpp", "out1", "*out2", "out3"]);
    enter("echo 6 > out4");
    visit.tab("out3").happens("dblclick", browser::stand_in::Details::default());
    visit.find("textbox", "New name for out3").fill("answer");
    hit("Enter");
    assert_eq!(visit.tabs(), ["main.cpp", "out1", "*out2", "answer", "out4"], "tabs stay in place");
    visit.tab("out2").focus();
    hit("Delete");
    assert_eq!(visit.tabs(), ["main.cpp", "*out1", "answer", "out4"]);
    visit.turn("Explorer…");
    assert_eq!(visit.files(), ["main.cpp", "answer", "out1", "out4"]);
}

#[test]
fn a_problem_holds_fifty_files() {
    let visit = with_explorer();
    for _ in 0..60 {
        new_file(&visit);
    }
    assert_eq!((visit.files().len(), visit.files()[50].as_str()), (51, "in50"));
    for button in visit.find_all("button", "New file") {
        assert_eq!(button.attribute("title").as_deref(), Some("A problem can have at most 50 files"));
    }
}

#[test]
fn arrow_keys_step_through_tabs_and_files_and_enter_opens_one() {
    let visit = with_explorer();
    new_file(&visit);
    visit.tab("in1").focus();
    for (keys, name) in [("ArrowRight", "main.cpp"), ("ArrowLeft", "in1"), ("Home", "main.cpp"), ("End", "in1")] {
        assert!(press(keys));
        assert_eq!(focused(), Some(visit.tab(name)), "{keys}");
    }
    let files = visit.find("tree", "Files").with_role("treeitem");
    files[1].focus();
    press("ArrowUp");
    assert_eq!(focused(), Some(files[0].clone()));
    assert!(press("Enter"), "or the editor, which gets the keyboard now, would take it as a new line");
    assert_eq!((visit.tabs(), main_editor().has_focus()), (vec!["*main.cpp".into(), "in1".into()], true));
    files[1].focus();
    hit("Delete");
    assert_eq!(visit.files(), ["main.cpp"]);
}

#[test]
fn settings_makes_the_file_that_a_way_of_judging_needs() {
    let visit = with_explorer();
    let make = |checker: &str, button: &str| {
        visit.press("Settings");
        visit.find("combobox", "Compare output").choose(checker);
        visit.press(button);
    };
    make("interactive", "Make interactor.cpp from an example");
    assert_eq!(visit.tabs(), ["main.cpp", "*interactor.cpp"]);
    assert!(main_editor().text().contains("\n  ifstream input(\"input.txt\");\n"));
    assert!(!visit.has("dialog", "Settings"));
    visit.press("Settings");
    assert!(!visit.has("button", "Make interactor.cpp from an example"));
    visit.press("Done");
    for _ in 0..60 {
        new_file(&visit);
    }
    make("custom", "Make checker.cpp from an example");
    assert_eq!(said(), ["A problem can have at most 50 files. Delete one first."]);
    assert!(visit.has("dialog", "Settings") && !visit.files().contains(&"checker.cpp".into()));
}
