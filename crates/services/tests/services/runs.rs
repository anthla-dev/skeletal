use std::cell::Cell;
use std::rc::Rc;

use browser::stand_in::{Count, advance, change, count, script, settle};
use browser::{Kind, Module, sleep};
use judge::{End, Trap, TrapKind, Verdict};
use sandbox::Said;
use services::Services;
use stage::{Act, programs, quick_compiler, runner, say, take};

use crate::setup::{cases, judge, problem, with_time_limit};

fn overflow() -> Act {
    Act::ends(End::Trapped(Trap { kind: TrapKind::BrowserStack, message: "too deep".into() }))
}

fn started() -> usize {
    count(Kind::Run).started
}

fn workers_for(times: &[f64]) -> Vec<usize> {
    let services = Services::default();
    let run = |source: String| {
        let before = started();
        judge(&services, problem(&source), cases(&[(&source, "")]));
        settle();
        started() - before
    };
    run("0".into());
    times.iter().enumerate().map(|(place, ms)| run(format!("{ms}{}", " ".repeat(place + 1)))).collect()
}

#[test]
fn a_worker_takes_the_next_program_too_as_long_as_they_are_short() {
    quick_compiler();
    programs(|asked| Act::takes(asked.number()));
    assert_eq!(workers_for(&[0.0; 8]), [0; 8]);
}

#[test]
fn a_worker_is_replaced_after_a_crash_and_once_its_programs_ran_for_long_enough_to_have_used_much_memory() {
    quick_compiler();
    programs(|asked| {
        let ms = asked.number();
        let trap = Trap { kind: TrapKind::Abort, message: String::new() };
        if ms < 0.0 { Act::ends(End::Trapped(trap)) } else { Act::takes(ms) }
    });
    assert_eq!(workers_for(&[-1.0, -1.0, 0.0, 9.0, 9.0, 9.0, 9.0, 0.0]), [1, 1, 0, 0, 0, 1, 0, 0]);
}

#[test]
fn a_worker_is_never_started_beside_a_program_which_would_slow_it_down() {
    quick_compiler();
    programs(|_| Act::takes(300.0));
    let services = Services::default();
    let _handle = services.start_run(problem("a"), cases(&[("", "")]), |_| {});
    advance(100.0);
    assert_eq!(count(Kind::Run), Count { started: 1, stopped: 0 });
    advance(100.0);
    assert_eq!(count(Kind::Run), Count { started: 2, stopped: 1 });
    advance(150.0 + 299.0);
    assert_eq!(count(Kind::Run), Count { started: 2, stopped: 1 });
    advance(1.0);
    assert_eq!(count(Kind::Run), Count { started: 3, stopped: 2 });
}

#[test]
fn a_worker_gives_back_the_memory_of_its_programs_when_no_other_follows() {
    quick_compiler();
    programs(|_| Act::default());
    let services = Services::default();
    judge(&services, problem("a"), cases(&[("", ""), ("", "")]));
    assert_eq!(count(Kind::Run), Count { started: 1, stopped: 0 });
    advance(1000.0);
    assert_eq!(count(Kind::Run), Count { started: 2, stopped: 1 });
    advance(60_000.0);
    assert_eq!(count(Kind::Run), Count { started: 2, stopped: 1 });
}

#[test]
fn a_program_that_does_not_end_is_stopped_after_its_time() {
    quick_compiler();
    programs(|_| Act::takes(1e9));
    let own = with_time_limit(problem("a"), 200);
    let result = judge(&Services::default(), own, cases(&[("", "")])).results().remove(0);
    assert_eq!((result.outcome.verdict, result.outcome.time_ms), (Verdict::TimeLimit, Some(1100.0)));
}

#[test]
fn a_program_that_never_starts_or_never_answers_is_the_fault_of_the_judge() {
    quick_compiler();
    let reason = || {
        let result = judge(&Services::default(), problem("a"), cases(&[("", "")])).results().remove(0);
        assert_eq!(result.outcome.verdict, Verdict::JudgeError);
        result.outcome.reason
    };
    runner(|_, _| sleep(1e9));
    assert!(reason().contains("the program did not start within 30 s"));
    runner(|inside, _| async move {
        say(&inside, &Said::Started);
        say(&inside, &Said::Finished);
        sleep(1e9).await;
    });
    assert!(reason().contains("comparing the output took longer than 60 s"));
    runner(|inside, _| async move {
        say(&inside, &Said::Started);
        inside.fail("");
    });
    assert!(reason().contains("the runner worker crashed"));
}

#[test]
fn a_worker_that_did_not_load_is_started_again_while_the_browser_is_online() {
    quick_compiler();
    let tries = Rc::new(Cell::new(0));
    let counted = Rc::clone(&tries);
    script(Kind::Run, move |inside| {
        counted.set(counted.get() + 1);
        async move { inside.fail("") }
    });
    let services = Services::default();
    let verdict = || judge(&services, problem("a"), cases(&[("", "")])).results().remove(0).outcome;
    assert_eq!(verdict().verdict, Verdict::JudgeError);
    assert!(tries.take() >= 6);
    change(|page| page.is_online = false);
    assert_eq!(verdict().verdict, Verdict::JudgeError);
    assert!(tries.take() <= 2);
    programs(|_| Act::default());
    assert_eq!(verdict().verdict, Verdict::Unchecked);
}

#[test]
fn a_case_runs_again_only_if_it_takes_much_longer_than_the_ones_before() {
    quick_compiler();
    let asked = programs(|asked| Act::takes(asked.number()));
    let services = Services::default();
    let runs = |first: &str, second: &str| {
        let told = judge(&services, problem(&format!("{first} {second}")), cases(&[(first, ""), (second, "")]));
        let times: Vec<_> = told.results().iter().filter_map(|result| result.outcome.time_ms).collect();
        assert_eq!(times, [first, second].map(|ms| ms.parse::<f64>().unwrap()));
        take(&asked).len()
    };
    assert_eq!(runs("1", "2"), 2);
    assert_eq!(runs("30", "30"), 3);
    assert_eq!(runs("30", "90"), 4);
    assert_eq!(runs("300", "300"), 3);
    assert_eq!(runs("30", "300"), 4);
    assert_eq!(runs("300", "30"), 3);
}

#[test]
fn a_program_too_deep_for_the_stack_of_the_browser_runs_again_with_stacks_of_its_own() {
    quick_compiler();
    let asked = programs(|asked| if asked.job.is_deep { Act::prints("1") } else { overflow() });
    let services = Services::default();
    let verdicts = || judge(&services, problem("a"), cases(&[("", "1"), ("", "1")])).verdicts();
    assert_eq!(verdicts(), [Verdict::Accepted; 2]);
    let runs = take(&asked);
    let depths: Vec<_> = runs.iter().map(|run| (run.job.is_deep, run.job.will_go_deeper)).collect();
    assert_eq!(depths, [(false, true), (true, false), (false, true), (true, false)]);
    let copies: Vec<_> = runs.into_iter().map(|run| run.copy).collect();
    let named = |name| Some(Module::named(name));
    assert_eq!(copies, [None, None, named("plain copy of a"), named("deep copy of a")]);

    change(|page| page.switches_stacks = false);
    assert_eq!(verdicts(), [Verdict::RuntimeError; 2]);
    assert!(take(&asked).iter().all(|run| !run.job.is_deep && !run.job.will_go_deeper));
}
