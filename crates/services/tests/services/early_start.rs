use browser::Kind;
use browser::stand_in::{advance, change, count, settle};
use browser::{Task, spawn};
use services::Services;
use stage::{Act, programs, quick_compiler};

use crate::setup::{cases, judge, problem};

fn start(services: &Services) {
    let services = services.clone();
    spawn(async move { services.start_early(|| problem("int main() {}").into()).await });
    settle();
}

#[test]
fn the_open_code_is_built_early_without_downloading_anything_for_it() {
    let asked = quick_compiler();
    programs(|_| Act::prints("1"));
    let services = Services::default();
    start(&services);
    advance(100.0);
    let request = asked.borrow()[0].clone();
    assert_eq!((request.only_if_kept, request.source()), (true, "int main() {}".into()));
    assert_eq!(count(Kind::Run).started, 1);
    let told = judge(&services, problem("int main() {}"), cases(&[("", "1")]));
    assert!(told.results()[0].outcome.verdict.is_accepted());
    assert_eq!(asked.borrow().len(), 1);
}

#[test]
fn nothing_starts_early_before_the_first_run() {
    let asked = quick_compiler();
    change(|page| page.keeps_files = false);
    start(&Services::default());
    assert!(asked.borrow().is_empty());
    assert_eq!(count(Kind::Run).started, 0);
}

#[test]
fn an_early_start_waits_until_the_tab_is_looked_at() {
    let asked = quick_compiler();
    change(|page| page.is_seen = false);
    let services = Services::default();
    start(&services);
    advance(10_000.0);
    assert!(asked.borrow().is_empty());
    change(|page| page.is_seen = true);
    settle();
    assert_eq!(asked.borrow().len(), 1);
}

#[test]
fn a_compiler_that_is_at_work_is_left_alone() {
    let asked = quick_compiler();
    let services = Services::default();
    let judged = services.clone();
    let _judging = Task::start(async move {
        judged.start_run(problem("int main() { return 0; }"), cases(&[("", "1")]), |_| {});
    });
    settle();
    start(&services);
    advance(1000.0);
    assert_eq!(asked.borrow().len(), 1);
    assert!(!asked.borrow()[0].only_if_kept);
}
