use browser::Kind;
use browser::stand_in::{Details, File, advance, answer, body, count, focused, main_editor, offer, said, saved};
use stage::{Act, programs, quick_compiler};

use crate::visit::{Change, TEMPLATE, Visit, hit};

fn name_of(visit: &Visit) -> String {
    visit.find("textbox", "Problem name").value().read()
}

fn name(visit: &Visit, name: &str) {
    visit.find("textbox", "Problem name").fill(name);
}

fn open(name: &str, contents: &str) -> Vec<String> {
    offer(File::new(name, contents));
    hit("Ctrl+o");
    said()
}

fn problem_with(source: &str) -> String {
    format!(r#"{{ "kind": "skeletal-problem", "version": 1, "source": "{source}" }}"#)
}

fn asks_before_leaving() -> bool {
    body().happens("beforeunload", Details::default())
}

#[test]
fn a_visit_starts_with_the_template_and_the_cursor_on_its_blank_line() {
    let visit = Visit::start();
    let editor = main_editor();
    assert_eq!((editor.path(), editor.language()), ("main.cpp".into(), "skeletal-cpp".into()));
    assert_eq!((editor.text().as_str(), editor.revealed(), editor.has_focus()), (TEMPLATE, Some((8, 3, true)), true));
    assert_eq!((name_of(&visit), visit.tabs()), (String::new(), vec!["*main.cpp".into()]));
    assert!(!visit.has("button", "Undo"));
}

#[test]
fn a_new_problem_stops_the_run_and_clears_what_belonged_to_the_old_one() {
    quick_compiler();
    programs(|_| Act::takes(5000.0));
    let visit = Visit::with_every_panel();
    name(&visit, "Old");
    main_editor().types("int main() {}\n");
    visit.press("Add case");
    visit.find("tablist", "Open files");
    hit("Ctrl+Enter");
    advance(1000.0);
    let (resets, stopped) = (main_editor().resets(), count(Kind::Run).stopped);
    visit.press("New problem");
    assert_eq!(count(Kind::Run).stopped, stopped + 1);
    advance(10_000.0);
    assert!(visit.headline().starts_with("Not run yet") && visit.badges().is_empty(), "{}", visit.headline());
    assert_eq!((name_of(&visit), main_editor().text()), (String::new(), TEMPLATE.into()));
    assert_eq!((main_editor().revealed(), main_editor().resets()), (Some((8, 3, false)), resets + 1));
    assert!(!visit.has("region", "Case 2"));
}

#[test]
fn undo_brings_back_the_last_problem_with_work_with_its_tabs_and_verdicts() {
    quick_compiler();
    programs(|_| Act::prints("4\n"));
    let visit = Visit::with_every_panel();
    visit.press("New problem");
    assert!(!visit.has("button", "Undo"), "there was no work to bring back");
    main_editor().types("mine");
    name(&visit, "A. Mine");
    visit.fill_case(1, "2", "4");
    visit.find("tablist", "Open files").parent().unwrap().find("button", "New file").click();
    visit.run();
    visit.press("New problem");
    visit.press("New problem");
    assert_eq!((visit.tabs(), visit.badges()), (vec!["*main.cpp".into()], Vec::new()));
    assert_eq!(visit.find("button", "Undo").attribute("title").as_deref(), Some("Bring back A. Mine"));
    visit.press("Undo");
    assert_eq!((name_of(&visit), visit.tabs()), ("A. Mine".into(), vec!["main.cpp".into(), "*in1".into()]));
    assert_eq!((visit.badges(), said()), (vec!["Accepted".into()], Vec::<String>::new()));
    visit.tab("main.cpp").click();
    assert_eq!(main_editor().text(), "mine");
    assert!(!visit.has("button", "Undo"), "it works one time");
}

#[test]
fn undo_asks_before_it_clears_work_and_keeps_only_the_last_problem() {
    quick_compiler();
    programs(|_| Act::takes(5000.0));
    let visit = Visit::with_every_panel();
    main_editor().types("first");
    visit.press("New problem");
    main_editor().types("second");
    hit("Ctrl+Enter");
    advance(1000.0);
    visit.press("New problem");
    main_editor().types("third");
    answer(false);
    visit.press("Undo");
    let question = "Bring back the problem you had before? This clears the problem you have open now.";
    assert_eq!((said(), main_editor().text()), (vec![question.into()], "third".into()));
    answer(true);
    visit.press("Undo");
    assert_eq!((main_editor().text(), visit.has("button", "Undo")), ("second".into(), false));
    assert!(visit.headline().starts_with("Not run yet"), "a run that was cut short leaves no verdict");
}

#[test]
fn a_problem_downloads_whole_and_opens_again_as_it_was() {
    let visit = Visit::with_every_panel();
    name(&visit, "A. Watermelon");
    main_editor().types("code");
    visit.fill_case(1, "8", "YES");
    visit.fill("Time limit", "1000");
    visit.find("tablist", "Open files").parent().unwrap().find("button", "New file").click();
    main_editor().types("1 2");
    assert!(hit("Ctrl+Shift+S"));
    let (file, contents) = saved().remove(0);
    assert_eq!(file, "A_Watermelon.skeletal.json");
    visit.press("New problem");
    assert_eq!(open("A.json", &contents), Vec::<String>::new());
    assert_eq!((name_of(&visit), main_editor().text()), ("A. Watermelon".into(), "code".into()));
    assert_eq!((visit.texts_of_case(1), visit.tabs()), (["8".into(), "YES".into()], vec!["*main.cpp".into()]));
    visit.press("Settings");
    assert_eq!(visit.find("spinbutton", "Time limit").value().read(), "1000");
    visit.press("Done");
    visit.find("tab", "Explorer").click();
    assert_eq!(visit.files(), ["main.cpp", "in1"]);
}

#[test]
fn a_file_that_cannot_be_opened_changes_nothing_and_one_that_can_says_what_was_left_out() {
    let visit = Visit::start();
    main_editor().types("mine");
    let said_about = |file: File| {
        offer(file);
        hit("Ctrl+o");
        said().concat()
    };
    let why = "Skeletal can’t open main.cpp. It isn’t a problem downloaded from Skeletal.";
    assert_eq!(said_about(File::new("main.cpp", "int main() {}")), why);
    let huge = said_about(File::unreadable("huge.json", 300.0 * 1024.0 * 1024.0));
    assert!(huge.ends_with("It has 300 MB, and a problem file can hold 256 MB."), "{huge}");
    let gone = said_about(File::unreadable("gone.json", 10.0));
    assert!(gone.starts_with("Your browser couldn’t read gone.json."), "{gone}");
    assert!(main_editor().text() == "mine" && !visit.has("button", "Undo"));
    let partly = r#"{ "kind": "skeletal-problem", "version": 1, "source": "theirs", "files": { "a/b": "" } }"#;
    assert_eq!(open("partly.json", partly), ["Opened partly.json, but some of it was left out: 1 file."]);
    assert_eq!(main_editor().text(), "theirs");
}

#[test]
fn the_work_from_before_stays_when_the_wrong_file_is_opened_first() {
    let visit = Visit::start();
    let undo = |visit: &Visit| {
        visit.press("Undo");
        main_editor().text()
    };
    main_editor().types("mine");
    open("wrong.json", &problem_with("wrong"));
    open("right.json", &problem_with("right"));
    assert_eq!((main_editor().text(), undo(&visit)), ("right".into(), "mine".into()));
    open("right.json", &problem_with("right"));
    name(&visit, "changed since");
    open("other.json", &problem_with("other"));
    assert_eq!(undo(&visit), "right");
}

#[test]
fn the_code_downloads_under_the_name_of_the_problem() {
    let visit = Visit::start();
    main_editor().types("code");
    assert!(hit("Ctrl+s"));
    name(&visit, "A. Watermelon");
    visit.press("Download .cpp");
    main_editor().commands("save");
    let watermelon: (String, String) = ("A_Watermelon.cpp".into(), "code".into());
    assert_eq!(saved(), [("Untitled-problem.cpp".into(), "code".into()), watermelon.clone(), watermelon]);
}

#[test]
fn a_name_holds_two_hundred_letters() {
    let visit = Visit::start();
    name(&visit, &"x".repeat(300));
    assert_eq!(name_of(&visit).len(), 200);
    assert_eq!(focused().map(|field| field.name()).as_deref(), Some("Problem name"));
}

#[test]
fn leaving_is_asked_about_only_while_it_would_lose_work() {
    let visit = Visit::with_every_panel();
    let everything_that_is_work: [Change; 4] = [
        ("code", |_| main_editor().types("int main() { return 1; }\n")),
        ("a name", |visit| name(visit, "A. Watermelon")),
        ("a case", |visit| visit.case(1).find("textbox", "Input").fill("8")),
        ("a file", |visit| visit.find("tablist", "Open files").parent().unwrap().find("button", "New file").click()),
    ];
    visit.press("Add case");
    visit.fill("Time limit", "1000");
    assert!(!asks_before_leaving(), "an empty case and a limit are soon made again");
    for (what, make) in everything_that_is_work {
        make(&visit);
        assert!(asks_before_leaving(), "{what} is lost without a question");
        visit.press("New problem");
        assert!(asks_before_leaving(), "the problem before can still be brought back");
        visit.press("Undo");
        visit.press("New problem");
        visit.press("Undo");
        open("nothing.json", &problem_with(""));
        visit.press("New problem");
    }
}
