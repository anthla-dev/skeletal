use std::rc::Rc;

use browser::Kind;
use browser::stand_in::{Inside, advance, ask_language, finish, focused, lose_editors, main_editor, script, settle};
use serde_json::{Value, json};
use stage::{Act, List, clang, programs, says, takes};

use crate::visit::{Visit, enter, hit, with_class};

fn markers() -> Vec<(u64, String, bool)> {
    let markers: Vec<Value> = serde_json::from_str(&main_editor().markers()).unwrap();
    let marker = |found: &Value| {
        let text = |key: &str| found[key].as_str().unwrap().into();
        (found["line"].as_u64().unwrap(), text("message"), found["isWarning"].as_bool().unwrap())
    };
    markers.iter().map(marker).collect()
}

fn careful_compiler() {
    clang(|request| match request.source() {
        source if source.contains("x = ;") => {
            says("main.cpp:2:5: error: expected expression\nin.cpp:1:1: warning: odd\n")
        }
        _ => takes(100.0),
    });
}

#[test]
fn mistakes_are_marked_while_one_types_in_the_file_that_has_them() {
    careful_compiler();
    let visit = Visit::start();
    enter("echo 5 > in.cpp");
    let broken = "#include \"in.cpp\"\nx = ;\n";
    main_editor().types(broken);
    advance(5000.0);
    assert_eq!(markers(), [(2, "expected expression".into(), false)]);
    visit.tab("in.cpp").click();
    assert_eq!(markers(), [(1, "odd".into(), true)]);
    visit.tab("main.cpp").click();
    main_editor().types("int main() {}\n");
    advance(5000.0);
    assert_eq!(markers(), []);
    main_editor().types(broken);
    visit.turn("Underline…");
    advance(5000.0);
    assert_eq!(markers(), []);
}

#[test]
fn a_run_marks_what_the_compiler_said_unless_the_code_changed_since() {
    careful_compiler();
    programs(|_| Act::default());
    let visit = Visit::with_every_panel();
    visit.turn("Underline…");
    main_editor().types("x = ;");
    visit.run();
    assert_eq!(markers().len(), 1);
    visit.press("New problem");
    assert_eq!(markers(), []);
    main_editor().types("x = ; ");
    hit("Ctrl+Enter");
    main_editor().types("int main() {}\n");
    visit.wait();
    assert_eq!(markers(), []);
}

#[test]
fn breadcrumbs_name_the_scopes_around_the_cursor() {
    let visit = Visit::start();
    let crumbs = |visit: &Visit| -> Vec<String> {
        with_class(visit, "crumb").iter().map(|crumb| crumb.children().last().unwrap().written()).collect()
    };
    let code = "struct Tree {\n  int depth() {\n    return 1;\n  }\n};\n";
    main_editor().types(code);
    main_editor().moves(code.find("return").unwrap());
    assert_eq!(crumbs(&visit), ["main.cpp", "Tree", "depth()"]);
    main_editor().moves(code.len());
    assert_eq!(crumbs(&visit), ["main.cpp"]);
}

#[test]
fn very_long_lines_wrap_so_that_all_of_them_show() {
    let visit = Visit::start();
    let wraps = || serde_json::from_str::<Value>(&main_editor().options()).unwrap()["wraps"] == json!(true);
    enter("echo 5 > in1");
    visit.tab("in1").click();
    assert!(!wraps());
    main_editor().types(&"1 ".repeat(10_000));
    visit.tab("main.cpp").click();
    assert!(!wraps());
    visit.tab("in1").click();
    assert!(wraps());
}

#[test]
fn a_page_whose_editor_does_not_arrive_keeps_the_work() {
    lose_editors(Some("Failed to fetch dynamically imported module"));
    let visit = Visit::start();
    assert!(visit.find("alert", "").written().starts_with("Something on this page broke"));
    assert!(visit.find("main", "").written().contains("Failed to fetch dynamically imported module"));
    assert_eq!(focused().map(|node| node.name()).as_deref(), Some("Download problem"));
    visit.press("Try again");
    assert!(visit.has("alert", ""), "it asks again, and it still doesn't arrive");
    lose_editors(None);
    visit.press("Try again");
    assert_eq!((visit.tabs(), main_editor().path()), (vec!["*main.cpp".into()], "main.cpp".into()));
}

fn clangd(answer: impl Fn(&str) -> Value + 'static) -> List<Inside> {
    let started = List::default();
    let (noted, answer) = (Rc::clone(&started), Rc::new(answer));
    script(Kind::Clangd, move |inside| {
        noted.borrow_mut().push(inside.clone());
        let answer = Rc::clone(&answer);
        async move {
            loop {
                let message: Value = serde_json::from_str(&inside.hear().await.text).unwrap();
                let (method, id) = (message["message"]["method"].as_str(), &message["message"]["id"]);
                if let Some(method) = method.filter(|_| id.is_number()) {
                    let result = if method == "initialize" { json!({}) } else { answer(method) };
                    inside.say(json!({ "id": id, "result": result }).to_string());
                }
                if method == Some("textDocument/didOpen") {
                    let params = json!({ "uri": "file:///work/main.cpp", "version": 1, "diagnostics": [] });
                    let published = json!({ "method": "textDocument/publishDiagnostics", "params": params });
                    inside.say(published.to_string());
                }
            }
        }
    });
    started
}

#[test]
fn clangd_answers_the_editor_and_settings_say_how_it_is_doing() {
    let server = clangd(|method| match method {
        "textDocument/hover" => json!({ "contents": { "kind": "markdown", "value": "**int**" } }),
        _ => json!([]),
    });
    let ask = || finish(ask_language("hover", None, 1, 2).unwrap());
    let visit = Visit::start();
    assert_eq!(ask(), None, "nobody knows while clangd is off");
    visit.press("Settings");
    visit.find("checkbox", "Code intelligence…").click();
    assert!(visit.find("status", "").written().starts_with("clangd is starting."));
    settle();
    advance(1000.0);
    assert_eq!(visit.find("status", "").written(), "clangd is ready.");
    assert_eq!(ask().as_deref(), Some(r#"{"contents":[{"value":"**int**"}]}"#));
    server.borrow()[0].fail("out of memory");
    settle();
    let stopped = visit.find("status", "").written();
    assert!(stopped.starts_with("clangd stopped.") && stopped.ends_with("What went wrong: out of memory"), "{stopped}");
}
