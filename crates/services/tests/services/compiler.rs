use std::cell::Cell;
use std::rc::Rc;

use browser::stand_in::{Count, Inside, advance, change, count, script, settle};
use browser::{Kind, Memory, Message, Module, sleep};
use services::{CodeHelp, RunEvent, Services, Wishes};
use stage::{Act, Clang, List, Request, clang, programs, quick_compiler, take, takes};

use crate::setup::{Told, cases, judge, problem};

const NOT_LOADED: &str = "couldn’t load the compiler. Check your connection, then try again.";
const CHECK_PAUSE_MS: f64 = 500.0;
const LOADS: &str = r#""loads""#;
const COMPILES: &str = r#"{"compiles":{"isQuick":true}}"#;
const BUILT: &str = r#"{"built":{"ok":true,"log":"","reason":null,"ms":70000}}"#;

fn builds(services: &Services, source: &str) -> (bool, bool, f64, Option<String>) {
    programs(|_| Act::default());
    let told = judge(services, problem(source), cases(&[("", "")]));
    let events = told.0.borrow();
    let Some(RunEvent::Compiled { result }) = events.first() else { panic!("nothing was compiled") };
    (result.ok, result.cached, result.time_ms, result.reason.clone())
}

fn sources(asked: &List<Request>) -> Vec<String> {
    take(asked).iter().map(Request::source).collect()
}

fn checks(services: &Services) -> CodeHelp {
    let help = services.help(problem(""), |_| {});
    help.follow(Wishes { clangd: false, squiggles: true });
    settle();
    help
}

#[test]
fn a_program_is_built_once_and_a_changed_one_again() {
    let asked = clang(|_| Clang { log: "main.cpp:1:1: warning: unused\n".into(), ..takes(300.0) });
    let services = Services::default();
    assert_eq!(builds(&services, "a"), (true, false, 300.0, None));
    assert_eq!(builds(&services, "a"), (true, true, 0.0, None));
    assert_eq!(builds(&services, "b"), (true, false, 300.0, None));
    assert_eq!(sources(&asked), ["a", "b"]);
    assert_eq!(count(Kind::Compile), Count { started: 1, stopped: 0 });
}

#[test]
fn the_sixteen_programs_built_last_are_kept() {
    let asked = quick_compiler();
    let services = Services::default();
    for number in 0..17 {
        builds(&services, &number.to_string());
    }
    take(&asked);
    assert!(builds(&services, "1").1);
    assert!(!builds(&services, "0").1);
    assert_eq!(sources(&asked), ["0"]);
}

#[test]
fn a_build_that_takes_a_minute_ends_its_worker_and_the_next_one_gets_clang_from_the_page() {
    let asked = clang(|request| takes(if request.source() == "endless" { 1e9 } else { 100.0 }));
    let services = Services::default();
    let too_long = (false, false, 60_000.0, Some("compiling took longer than 60 s".into()));
    assert_eq!(builds(&services, "endless"), too_long);
    assert_eq!(count(Kind::Compile), Count { started: 1, stopped: 1 });
    assert!(builds(&services, "a").0);
    assert_eq!(sources(&asked), ["endless", "a"]);
}

#[test]
fn the_minute_starts_again_after_a_part_of_clang_was_loaded_that_few_programs_need() {
    let second_part_ms = Rc::new(Cell::new(50_000.0));
    let takes_ms = Rc::clone(&second_part_ms);
    script(Kind::Compile, move |inside| {
        let takes_ms = takes_ms.get();
        async move {
            inside.hear().await;
            for (said, ms) in [(COMPILES, 50_000.0), (LOADS, 90_000.0), (COMPILES, takes_ms)] {
                inside.say(said.to_owned());
                sleep(ms).await;
            }
            inside.say(Message { memories: vec![Memory::from(&b"a"[..])], ..BUILT.to_owned().into() });
        }
    });
    assert_eq!(builds(&Services::default(), "a"), (true, false, 70_000.0, None));
    assert!(browser::now_ms() >= 190_000.0);
    second_part_ms.set(61_000.0);
    let too_long = (false, false, 60_000.0, Some("compiling took longer than 60 s".into()));
    assert_eq!(builds(&Services::default(), "a"), too_long);
}

#[test]
fn the_next_worker_gets_every_part_of_clang_that_earlier_ones_loaded() {
    const PARTS: [&str; 2] = ["clang.wasm", "clang-data.wasm"];
    let given: List<Vec<String>> = List::default();
    let noted = Rc::clone(&given);
    let load = |inside: &Inside, name: &str| {
        inside.say(Message { module: Some(Module::named(name)), ..name.to_owned().into() });
    };
    script(Kind::Compile, move |inside| {
        let noted = Rc::clone(&noted);
        async move {
            let mut parts = Vec::new();
            let mut message = inside.hear().await;
            while let Some(module) = message.module {
                assert_eq!(module, Module::named(&message.text));
                parts.push(message.text);
                message = inside.hear().await;
            }
            if let Some(next) = PARTS.get(parts.len()) {
                load(&inside, next);
            }
            noted.borrow_mut().push(parts);
            inside.fail("crashed");
        }
    });
    let services = Services::default();
    for _ in 0..3 {
        builds(&services, "a");
    }
    assert_eq!(take(&given), [&PARTS[..0], &PARTS[..1], &PARTS[..2]]);
}

#[test]
fn a_compiler_that_did_not_load_is_asked_for_again_while_the_browser_is_online() {
    let tries = Rc::new(Cell::new(0));
    let counted = Rc::clone(&tries);
    script(Kind::Compile, move |inside| {
        counted.set(counted.get() + 1);
        async move {
            inside.hear().await;
            inside.fail("");
        }
    });
    let services = Services::default();
    let failed = (false, false, 0.0, Some(NOT_LOADED.into()));
    assert_eq!(builds(&services, "a"), failed);
    assert_eq!(tries.take(), 6);
    assert!(browser::now_ms() >= 15_500.0);

    change(|page| page.is_online = false);
    assert_eq!(builds(&services, "a"), failed);
    assert_eq!(tries.take(), 1);

    let asked = quick_compiler();
    assert!(builds(&services, "a").0);
    assert_eq!(asked.borrow().len(), 1);
}

#[test]
fn a_compiler_that_crashed_is_replaced() {
    script(Kind::Compile, |inside| async move {
        inside.hear().await;
        inside.say(COMPILES.to_owned());
        inside.fail("");
    });
    let services = Services::default();
    assert_eq!(builds(&services, "a").3.as_deref(), Some("the compiler worker crashed"));
    quick_compiler();
    assert!(builds(&services, "a").0);
}

#[test]
fn a_browser_without_exceptions_is_told_so_before_anything_loads() {
    quick_compiler();
    change(|page| page.runs_exceptions = false);
    let services = Services::default();
    let reason = builds(&services, "void f() { throw 1; }").3.unwrap();
    assert!(reason.starts_with("this browser is too old for try, catch and throw"), "{reason}");
    assert_eq!(count(Kind::Compile).started, 0);
    assert!(builds(&services, "int x;").0);
}

#[test]
fn a_slow_check_gives_way_to_a_build_and_comes_after_it_again() {
    let asked = clang(|request| Clang { is_slow: request.is_check(), ..takes(2000.0) });
    let services = Services::default();
    let help = checks(&services);
    help.edited(problem("check"));
    advance(CHECK_PAUSE_MS + 100.0);
    let started_at = browser::now_ms();
    assert!(builds(&services, "build").0);
    assert!(browser::now_ms() - started_at < 2500.0);
    assert_eq!(count(Kind::Compile), Count { started: 2, stopped: 1 });
    assert_eq!(sources(&asked), ["check", "build", "check"]);
}

#[test]
fn a_quick_check_is_finished_before_a_build_and_keeps_the_compiler() {
    let asked = clang(|_| takes(200.0));
    let services = Services::default();
    let help = checks(&services);
    help.edited(problem("check"));
    advance(CHECK_PAUSE_MS + 100.0);
    assert!(builds(&services, "build").0);
    assert_eq!(count(Kind::Compile), Count { started: 1, stopped: 0 });
    assert_eq!(sources(&asked), ["check", "build"]);
}

#[test]
fn a_cancelled_build_ends_its_worker_and_the_next_in_line_has_its_turn() {
    let asked = clang(|_| takes(1000.0));
    programs(|_| Act::default());
    let services = Services::default();
    let (first, second) = (Told::default(), Told::default());
    let one = || cases(&[("", "")]);
    let handle = services.start_run(problem("first"), one(), first.listener());
    let _other = services.start_run(problem("second"), one(), second.listener());
    advance(500.0);
    handle.cancel();
    assert!(first.0.borrow().is_empty());
    settle();
    assert_eq!(first.names(), ["caseFinished", "finished"]);
    assert_eq!(count(Kind::Compile), Count { started: 2, stopped: 1 });
    advance(1100.0);
    assert_eq!(second.names(), ["compiled", "caseStarted", "caseFinished", "finished"]);
    assert_eq!(sources(&asked), ["first", "second"]);
}
