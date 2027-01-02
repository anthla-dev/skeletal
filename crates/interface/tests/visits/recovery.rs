use browser::stand_in::{Details, Node, answer, body, focused, main_editor, said, saved};
use stage::{Act, programs, quick_compiler};

use crate::visit::{TEMPLATE, Visit, enter, hit};

fn break_down(visit: Visit) -> Visit {
    visit.remove();
    drop(visit);
    let root = Node::element("div");
    body().insert(&root, None);
    let page = interface::start_again(&root, "21.1.0", "TypeError: the panel broke".into());
    Visit::of(root, page)
}

fn working() -> Visit {
    quick_compiler();
    programs(|_| Act::prints("4\n"));
    let visit = Visit::with_every_panel();
    main_editor().types("first");
    visit.press("New problem");
    main_editor().types("int main() {}");
    visit.find("textbox", "Problem name").fill("A. Broken");
    visit.fill_case(1, "2", "4");
    enter("echo 5 > in1");
    visit.turn("Explorer…");
    visit.fill("Font size", "20");
    visit.open_menu("Test cases").find("menuitem", "Move to the bottom panel").click();
    visit.run();
    visit
}

#[test]
fn a_page_that_broke_offers_the_work_first() {
    let visit = break_down(working());
    let alert = visit.find("alert", "").written();
    assert!(
        alert.contains("Something on this page broke") && alert.contains("Your code, cases and files are still here")
    );
    assert!(visit.find("main", "").written().ends_with("TypeError: the panel broke"));
    assert_eq!(focused(), Some(visit.find("button", "Download problem")));
    assert!(body().happens("beforeunload", Details::default()), "leaving would still lose the work");
    visit.press("Download problem");
    visit.press("Download .cpp");
    assert!(hit("Ctrl+s") && hit("Ctrl+Shift+S") && !hit("s") && !hit("Ctrl+Enter"));
    let names: Vec<_> = saved().into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["A_Broken.skeletal.json", "A_Broken.cpp", "A_Broken.cpp", "A_Broken.skeletal.json"]);
}

#[test]
fn trying_again_brings_the_work_and_the_settings_back_without_verdicts() {
    let visit = break_down(working());
    visit.press("Try again");
    assert_eq!(visit.panels(), ["bottom Output", "*bottom Terminal", "*right Test cases"]);
    assert_eq!((main_editor().text(), visit.tabs()), ("int main() {}".into(), vec!["*main.cpp".into(), "in1".into()]));
    assert_eq!(visit.find("textbox", "Problem name").value().read(), "A. Broken");
    assert_eq!((visit.texts_of_case(1), visit.badges()), (["2".into(), "4".into()], Vec::<String>::new()));
    assert!(main_editor().options().contains("\"fontSize\":20"));
    visit.run();
    assert_eq!(visit.badges(), ["Accepted"]);
    answer(true);
    visit.press("Undo");
    assert_eq!((main_editor().text().as_str(), said().len()), ("first", 1));
}

#[test]
fn a_page_that_breaks_twice_still_has_the_work() {
    let visit = break_down(break_down(working()));
    visit.press("Try again");
    assert_eq!(main_editor().text(), "int main() {}");
    let visit = break_down(visit);
    visit.press("Try again");
    assert_eq!(main_editor().text(), "int main() {}");
}

#[test]
fn a_page_that_broke_before_there_was_any_work_starts_with_the_template() {
    let root = Node::element("div");
    body().insert(&root, None);
    let page = interface::start_again(&root, "21.1.0", "Error: no window here".into());
    let visit = Visit::of(root, page);
    assert!(!body().happens("beforeunload", Details::default()));
    visit.press("Try again");
    assert_eq!((main_editor().text().as_str(), visit.panels()), (TEMPLATE, vec!["*bottom Terminal".into()]));
}
