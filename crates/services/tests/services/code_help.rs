use std::cell::RefCell;
use std::rc::Rc;

use browser::Kind;
use browser::stand_in::{Inside, advance, count, finish, script, settle};
use common::limits::LIMITS;
use problem::Problem;
use serde_json::{Value, json};
use services::{CodeHelp, HelpEvent, Intelligence, Question, Services, Wishes};
use source::{Diagnostic, Severity, Standard};
use stage::{List, quick_compiler, take};

use crate::setup::{problem, with_files};

const BOTH: Wishes = Wishes { clangd: true, squiggles: true };
const NO_CLANGD: Wishes = Wishes { clangd: false, squiggles: true };
const FILE: &str = "file:///work/main.cpp";
const NOTHING: [Value; 0] = [];

#[derive(Default)]
struct Server {
    inside: RefCell<Option<Inside>>,
    heard: List<Value>,
}

impl Server {
    fn start() -> Rc<Self> {
        let server = Rc::new(Self::default());
        let own = Rc::clone(&server);
        script(Kind::Clangd, move |inside| {
            own.inside.replace(Some(inside.clone()));
            let heard = Rc::clone(&own.heard);
            async move {
                loop {
                    let message: Value = serde_json::from_str(&inside.hear().await.text).unwrap();
                    if message["message"]["method"] == "initialize" {
                        inside.say(json!({ "id": message["message"]["id"], "result": {} }).to_string());
                    }
                    heard.borrow_mut().push(message);
                }
            }
        });
        server
    }

    fn inside(&self) -> Inside {
        self.inside.borrow().clone().unwrap()
    }

    fn say(&self, message: &Value) {
        self.inside().say(message.to_string());
        settle();
    }

    fn publish(&self, version: u32, diagnostics: &Value) {
        let params = json!({ "uri": FILE, "version": version, "diagnostics": diagnostics });
        self.say(&json!({ "method": "textDocument/publishDiagnostics", "params": params }));
    }

    fn heard(&self) -> Vec<Value> {
        settle();
        take(&self.heard)
    }

    fn texts(&self) -> Vec<String> {
        let text = |heard: &Value| Some(heard["message"]["params"]["contentChanges"][0]["text"].as_str()?.into());
        self.heard().iter().filter_map(text).collect()
    }
}

fn found(line: u32, severity: u8, message: &str) -> Value {
    let at = |character: u32| json!({ "line": line, "character": character });
    json!({ "range": { "start": at(4), "end": at(6) }, "severity": severity, "message": message })
}

fn mark(line: u32, severity: Severity, message: &str) -> Diagnostic {
    let message = message.into();
    Diagnostic { file: None, line, column: 5, end_line: Some(line), end_column: Some(7), severity, message }
}

struct Told {
    marks: List<Vec<Diagnostic>>,
    states: List<Intelligence>,
}

fn help(first: Problem) -> (CodeHelp, Told) {
    let told = Told { marks: List::default(), states: List::default() };
    let (marks, states) = (Rc::clone(&told.marks), Rc::clone(&told.states));
    let help = Services::default().help(first, move |event| match event {
        HelpEvent::Diagnostics(found) => marks.borrow_mut().push(found),
        HelpEvent::Intelligence(now) => states.borrow_mut().push(now),
    });
    (help, told)
}

fn ready(server: &Server, first: &str) -> (CodeHelp, Told) {
    let (help, told) = help(problem(first));
    help.follow(BOTH);
    server.heard();
    server.publish(1, &json!([]));
    assert_eq!(take(&told.states), [Intelligence::Loading, Intelligence::Ready]);
    take(&told.marks);
    (help, told)
}

fn ask(help: &CodeHelp, question: Question) -> Option<Value> {
    finish(help.ask(question, 3, 4)).map(|answer| serde_json::from_str(answer.get()).unwrap())
}

#[test]
fn clangd_starts_when_it_is_turned_on_with_the_code_of_that_moment() {
    let server = Server::start();
    let (help, told) = help(problem(""));
    help.follow(NO_CLANGD);
    help.edited(problem("int a;"));
    settle();
    assert_eq!((count(Kind::Clangd).started, ask(&help, Question::Hover)), (0, None));

    help.follow(BOTH);
    let heard = server.heard();
    assert_eq!(take(&told.states), [Intelligence::Loading]);
    assert_eq!(heard[0], json!({ "files": {} }));
    let methods: Vec<_> = heard[1..].iter().map(|heard| heard["message"]["method"].as_str().unwrap()).collect();
    assert_eq!(methods, ["initialize", "initialized", "textDocument/didOpen"]);
    let options = &heard[1]["message"]["params"]["initializationOptions"];
    let command = &options["compilationDatabaseChanges"]["/work/main.cpp"];
    assert_eq!(command["workingDirectory"], "/work");
    let flags = command["compilationCommand"].as_array().unwrap();
    assert!(flags.contains(&"-std=c++23".into()) && flags.ends_with(&["-c".into(), "/work/main.cpp".into()]));
    assert_eq!(options["fallbackFlags"].as_array().unwrap(), &flags[1..flags.len() - 2]);
    let opened = &heard[3]["message"]["params"]["textDocument"];
    assert_eq!(opened, &json!({ "uri": FILE, "languageId": "cpp", "version": 1, "text": "int a;" }));
    assert_eq!(heard[3]["message"]["jsonrpc"], "2.0");
    assert_eq!(ask(&help, Question::Hover), None);
}

#[test]
fn clangd_takes_over_the_marks_once_it_has_seen_the_latest_code() {
    let (server, asked) = (Server::start(), quick_compiler());
    let (help, told) = help(problem("int a;"));
    help.follow(BOTH);
    server.heard();
    help.edited(problem("int b;"));
    help.edited(Problem { std: Standard::Cpp20, ..problem("int b;") });
    let heard = server.heard();
    assert_eq!(heard[0]["message"]["params"]["contentChanges"][0]["text"], "int b;");
    assert_eq!((heard[1]["message"]["method"].as_str(), heard.len()), (Some("workspace/didChangeConfiguration"), 2));
    assert!(heard[1].to_string().contains("-std=c++20"));

    server.publish(1, &json!([found(1, 1, "old")]));
    assert_eq!(take(&told.states), [Intelligence::Loading]);
    server.publish(2, &json!([found(1, 1, "bad"), found(2, 2, "odd"), found(3, 3, "a hint")]));
    assert_eq!(take(&told.states), [Intelligence::Ready]);
    assert_eq!(take(&told.marks), [[mark(2, Severity::Error, "bad"), mark(3, Severity::Warning, "odd")]]);

    help.edited(problem("int c;"));
    advance(f64::from(LIMITS.check_pause_ms) * 4.0);
    assert!(asked.borrow().is_empty());
}

#[test]
fn a_question_goes_to_clangd_and_its_answer_comes_back_as_it_is() {
    let server = Server::start();
    let (help, _) = ready(&server, "int a;");
    let asks = |question: Question, method: &str, context: Value| {
        let answer = help.ask(question, 3, 4);
        let heard = server.heard().remove(0)["message"].clone();
        assert_eq!(heard["method"], method);
        let at = json!({ "line": 2, "character": 3 });
        assert_eq!(heard["params"], json!({ "textDocument": { "uri": FILE }, "position": at, "context": context }));
        server.say(&json!({ "id": heard["id"], "result": { "for": method } }));
        assert_eq!(finish(answer).unwrap().get(), json!({ "for": method }).to_string());
    };
    let typed = json!({ "triggerKind": 2, "triggerCharacter": "." });
    asks(Question::Completion { trigger: Some(".".into()) }, "textDocument/completion", typed);
    asks(Question::Completion { trigger: None }, "textDocument/completion", json!({ "triggerKind": 1 }));
    asks(Question::Hover, "textDocument/hover", Value::Null);
    asks(Question::SignatureHelp, "textDocument/signatureHelp", Value::Null);
    asks(Question::Definition, "textDocument/definition", Value::Null);
}

#[test]
fn a_question_without_an_answer_ends_too() {
    let server = Server::start();
    let (help, _) = ready(&server, "int a;");
    let replies = [json!({ "result": null }), json!({ "error": { "code": -1, "message": "no" } })];
    for reply in replies {
        let answer = help.ask(Question::Hover, 1, 1);
        let mut reply = reply.clone();
        reply["id"] = server.heard()[0]["message"]["id"].clone();
        server.say(&reply);
        assert!(finish(answer).is_none());
    }
    let answer = help.ask(Question::Hover, 1, 1);
    help.follow(NO_CLANGD);
    assert!(finish(answer).is_none());
}

#[test]
fn what_clangd_asks_the_page_gets_an_empty_answer() {
    let server = Server::start();
    let (_help, _) = ready(&server, "int a;");
    server.say(&json!({ "id": "x7", "method": "window/workDoneProgress/create", "params": {} }));
    assert_eq!(server.heard(), [json!({ "message": { "jsonrpc": "2.0", "id": "x7", "result": null } })]);
}

#[test]
fn clangd_rests_during_a_run_and_hears_only_the_last_change_after_it() {
    let server = Server::start();
    let (help, told) = ready(&server, "int a;");
    help.hold(true);
    help.edited(problem("int c;"));
    help.edited(problem("int d;"));
    assert_eq!(server.heard(), NOTHING);
    assert_eq!(ask(&help, Question::Hover), None);
    help.built(&problem("int d;"), vec![mark(9, Severity::Error, "from the build")]);
    assert!(told.marks.borrow().is_empty());
    help.hold(false);
    assert_eq!(server.texts(), ["int d;"]);
}

#[test]
fn a_change_in_an_included_file_waits_for_a_longer_pause_and_makes_clangd_build_again() {
    let server = Server::start();
    let (help, _) = ready(&server, "#include \"lib.h\"");
    let with = |text: &str| with_files(problem("#include \"lib.h\""), &[("lib.h", text)]);
    help.edited(with("int a;"));
    advance(1400.0);
    help.edited(with("int b;"));
    advance(1400.0);
    assert_eq!(server.heard(), NOTHING);
    advance(100.0);
    let heard = server.heard();
    assert_eq!(heard[0], json!({ "files": { "lib.h": "int b;" } }));
    assert_eq!(heard[1]["message"]["params"]["forceRebuild"], true);

    help.edited(with("int c;"));
    help.edited(Problem { source: "#include \"lib.h\"\n".into(), ..with("int c;") });
    let heard = server.heard();
    assert_eq!((&heard[0]["files"]["lib.h"], heard.len()), (&"int c;".into(), 2));
    advance(5000.0);
    assert_eq!(server.heard(), NOTHING);
}

#[test]
fn a_clangd_that_failed_says_why_and_stays_off_until_it_is_turned_on_again() {
    let (server, asked) = (Server::start(), quick_compiler());
    let (help, told) = ready(&server, "int a;");
    help.edited(problem("int b;"));
    server.inside().fail("out of memory");
    settle();
    assert_eq!(take(&told.states), [Intelligence::Failed("out of memory".into())]);
    assert_eq!(count(Kind::Clangd).stopped, 1);
    advance(LIMITS.check_pause_ms.into());
    assert_eq!(asked.borrow().len(), 1);
    help.follow(BOTH);
    assert_eq!(count(Kind::Clangd).started, 1);

    help.follow(NO_CLANGD);
    help.follow(BOTH);
    assert_eq!(take(&told.states), [Intelligence::Off, Intelligence::Loading]);
    help.follow(NO_CLANGD);
    settle();
    let clangds = count(Kind::Clangd);
    assert_eq!((clangds.started, clangds.stopped), (2, 2));
}

#[test]
fn a_clangd_that_never_started_says_so() {
    let server = Server::start();
    let (help, told) = help(problem(""));
    help.follow(BOTH);
    settle();
    server.say(&json!({ "failed": "no such file" }));
    assert_eq!(told.states.borrow().last(), Some(&Intelligence::Failed("no such file".into())));
    help.follow(NO_CLANGD);
    help.follow(BOTH);
    settle();
    server.inside().fail("");
    settle();
    assert_eq!(told.states.borrow().last(), Some(&Intelligence::Failed("the clangd worker crashed".into())));
}

#[test]
fn marks_of_clangd_are_shown_only_if_they_are_wanted() {
    let server = Server::start();
    let (help, told) = ready(&server, "int a;");
    help.follow(Wishes { squiggles: false, ..BOTH });
    server.publish(1, &json!([found(1, 1, "bad")]));
    assert!(told.marks.borrow().is_empty());
}
