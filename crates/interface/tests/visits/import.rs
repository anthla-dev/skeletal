use browser::Kind;
use browser::stand_in::{address_hash, advance, answer, count, focused, main_editor, said, settle, visit as open_link};
use common::limits::LIMITS;
use source::Standard;
use stage::{Act, programs, quick_compiler};

use crate::visit::{TEMPLATE, Visit, enter, hit};

fn page(name: &str) -> String {
    format!(
        "{name}\ntime limit per test\n1 second\nmemory limit per test\n512 megabytes\nExample\nInput\n1 2\nOutput\n3\n"
    )
}

fn link(text: &str) -> String {
    let json = serde_json::json!({ "text": text }).to_string();
    let encoded: Vec<_> = json.bytes().map(|byte| format!("%{byte:02x}")).collect();
    format!("#import={}", encoded.concat())
}

fn paste(visit: &Visit, text: &str) {
    visit.press("Import");
    visit.find("textbox", "Text of the problem’s page").paste(text);
    settle();
}

fn name_of(visit: &Visit) -> String {
    visit.find("textbox", "Problem name").value().read()
}

fn settings_of(visit: &Visit) -> [String; 3] {
    visit.press("Settings");
    let limit = |name: &str| visit.find("spinbutton", name).value().read();
    let settings =
        [limit("Time limit"), limit("Memory limit"), visit.find("combobox", "Compare output").value().read()];
    visit.press("Done");
    settings
}

#[test]
fn a_copied_page_is_imported_as_it_is_pasted_and_turns_on_test_cases() {
    let visit = Visit::start();
    paste(&visit, &page("A. Sum"));
    assert!(!visit.has("dialog", "Import a problem from Codeforces"));
    assert_eq!((name_of(&visit), said()), ("A. Sum".into(), Vec::<String>::new()));
    assert_eq!(settings_of(&visit), ["1000", "512", "tokens"]);
    assert_eq!(visit.texts_of_case(1), ["1 2", "3"]);
    assert_eq!(
        (main_editor().text().as_str(), visit.panels()),
        (TEMPLATE, vec!["*bottom Terminal".into(), "*right Test cases".into()])
    );
    assert!(!visit.has("button", "Undo") && !visit.is_running());
    visit.press("Hide the right side bar");
    paste(&visit, &page("B. Next"));
    assert_eq!(visit.panels(), ["*bottom Terminal", "right Test cases"], "a folded panel stays folded");
}

#[test]
fn an_import_can_keep_the_code_and_files_and_undo_brings_back_what_was_there() {
    quick_compiler();
    programs(|_| Act::takes(5000.0));
    let visit = Visit::with_every_panel();
    main_editor().types("int main() {}");
    enter("echo 5 > in1");
    visit.find("combobox", "C++ standard").choose(Standard::Cpp20.name());
    visit.choose("Compare output", "exact");
    hit("Ctrl+Enter");
    advance(1000.0);
    let stopped = count(Kind::Run).stopped;
    paste(&visit, &page("A. Sum"));
    assert_eq!(count(Kind::Run).stopped, stopped + 1);
    let kept = |visit: &Visit| {
        let standard = visit.find("combobox", "C++ standard").value().read();
        (name_of(visit), main_editor().text(), visit.files().len(), standard)
    };
    visit.find("tab", "Explorer").click();
    assert_eq!(
        kept(&visit),
        ("A. Sum".into(), "int main() {}".into(), 2, "c++20".into()),
        "a problem without a name keeps its code"
    );
    assert_eq!(settings_of(&visit)[2], "tokens");
    paste(&visit, &page("B. Next"));
    assert_eq!(kept(&visit), ("B. Next".into(), TEMPLATE.into(), 1, "c++23".into()), "one with a name starts over");
    visit.press("Undo");
    assert_eq!(kept(&visit), ("A. Sum".into(), "int main() {}".into(), 2, "c++20".into()));
    visit.press("Import");
    visit.find("checkbox", "Keep the code and files I have now").click();
    visit.find("textbox", "Text of the problem’s page").paste(&page("C. Last"));
    assert_eq!(kept(&visit), ("C. Last".into(), "int main() {}".into(), 2, "c++20".into()));
}

#[test]
fn text_without_a_problem_stays_in_the_dialog_which_says_so() {
    let visit = Visit::start();
    paste(&visit, "int main() {}");
    let dialog = visit.find("dialog", "Import a problem from Codeforces");
    assert!(!dialog.has("alert", ""), "typing clears the message, and a paste types");
    dialog.find("button", "Import").click();
    assert!(dialog.find("alert", "").written().starts_with("Skeletal finds no problem in this text."));
    let field = dialog.find("textbox", "Text of the problem’s page");
    field.fill(&page("A. Sum"));
    assert!(!dialog.has("alert", ""));
    dialog.find("button", "Import").click();
    assert_eq!(name_of(&visit), "A. Sum");
}

#[test]
fn the_bookmark_is_for_dragging_and_says_so_when_it_is_clicked() {
    let visit = Visit::start();
    visit.press("Import");
    let dialog = visit.find("dialog", "Import a problem from Codeforces");
    let bookmark = dialog.find("link", "Import into Skeletal");
    assert_eq!(bookmark.attribute("href").as_deref(), Some("javascript:https://skeletal.test/#import="));
    bookmark.click();
    assert!(dialog.find("alert", "").written().starts_with("Drag the link to your bookmarks bar"));
    assert!(!hit("Ctrl+Enter") && !hit("Ctrl+s"), "the page's keys rest while a dialog is open");
    dialog.find("button", "Cancel").click();
    assert_eq!(focused().map(|node| node.name()).as_deref(), Some("Import"));
}

#[test]
fn a_link_brings_a_problem_and_is_gone_from_the_address() {
    open_link(&link(&page("A. Sum")));
    let visit = Visit::start();
    assert_eq!((name_of(&visit), address_hash()), ("A. Sum".into(), String::new()));
    assert_eq!(visit.texts_of_case(1), ["1 2", "3"]);
    advance(1000.0);
    assert_eq!((said(), main_editor().text().as_str()), (Vec::new(), TEMPLATE));
}

#[test]
fn a_link_that_holds_no_problem_says_so_once_the_page_shows() {
    open_link("#import=%7B");
    let visit = Visit::start();
    assert_eq!((name_of(&visit), said()), (String::new(), Vec::<String>::new()));
    advance(200.0);
    assert!(said().concat().starts_with("This link should bring a problem from Codeforces"));
    assert_eq!(address_hash(), "");
}

#[test]
fn what_an_import_leaves_out_is_said() {
    let visit = Visit::start();
    let huge = "7".repeat(LIMITS.case_chars as usize + 1);
    paste(&visit, &page("A. Long").replace("1 2", &huge));
    answer(true);
    let said = said().concat();
    assert!(said.starts_with("Imported A. Long.\n\n"), "{said}");
}
