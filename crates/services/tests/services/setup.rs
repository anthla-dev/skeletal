use std::rc::Rc;

use browser::stand_in::{advance, settle};
use judge::{Checker, Settings, Verdict};
use problem::{Files, Problem, TestCase};
use services::{CaseResult, RunEvent, RunSummary, Services};
use stage::List;

pub(crate) fn problem(source: &str) -> Problem {
    with_time_limit(Problem::new(source.into()), 1000)
}

pub(crate) fn with_time_limit(problem: Problem, time_limit_ms: u32) -> Problem {
    Problem { settings: Settings { time_limit_ms, ..problem.settings }, ..problem }
}

pub(crate) fn with_memory_limit(problem: Problem, memory_limit_mb: u32) -> Problem {
    Problem { settings: Settings { memory_limit_mb, ..problem.settings }, ..problem }
}

pub(crate) fn with_checker(problem: Problem, checker: Checker) -> Problem {
    Problem { settings: Settings { checker, ..problem.settings }, ..problem }
}

pub(crate) fn with_files(problem: Problem, texts: &[(&str, &str)]) -> Problem {
    let mut files = Files::default();
    for (name, text) in texts {
        files.set(name, &(*text).into());
    }
    Problem { files, ..problem }
}

pub(crate) fn cases(all: &[(&str, &str)]) -> Vec<TestCase> {
    let case = |&(input, expected): &(&str, &str)| {
        TestCase::new(input.into(), (!expected.is_empty()).then(|| expected.into()))
    };
    all.iter().map(case).collect()
}

#[derive(Default)]
pub(crate) struct Told(pub(crate) List<RunEvent>);

impl Told {
    pub(crate) fn listener(&self) -> impl Fn(RunEvent) + 'static + use<> {
        let told = Rc::clone(&self.0);
        move |event| told.borrow_mut().push(event)
    }

    pub(crate) fn results(&self) -> Vec<CaseResult> {
        let result = |event: &RunEvent| match event {
            RunEvent::CaseFinished { result } => Some((**result).clone()),
            _ => None,
        };
        self.0.borrow().iter().filter_map(result).collect()
    }

    pub(crate) fn verdicts(&self) -> Vec<Verdict> {
        self.results().into_iter().map(|result| result.outcome.verdict).collect()
    }

    pub(crate) fn summary(&self) -> Option<RunSummary> {
        match self.0.borrow().last() {
            Some(RunEvent::Finished { summary }) => Some(summary.clone()),
            _ => None,
        }
    }

    pub(crate) fn failure(&self) -> Option<String> {
        match self.0.borrow().last() {
            Some(RunEvent::Failed { message }) => Some(message.clone()),
            _ => None,
        }
    }

    pub(crate) fn names(&self) -> Vec<&'static str> {
        let name = |event: &RunEvent| match event {
            RunEvent::Compiled { .. } => "compiled",
            RunEvent::CaseStarted { .. } => "caseStarted",
            RunEvent::CaseFinished { .. } => "caseFinished",
            RunEvent::Sampling => "sampling",
            RunEvent::Sampled { .. } => "sampled",
            RunEvent::Finished { .. } => "finished",
            RunEvent::Failed { .. } => "failed",
        };
        self.0.borrow().iter().map(name).collect()
    }

    pub(crate) fn is_over(&self) -> bool {
        self.summary().is_some() || self.failure().is_some()
    }
}

const LONGEST_WAIT_MS: f64 = 600_000.0;
const STEP_MS: f64 = 10.0;

pub(crate) fn judge(services: &Services, problem: Problem, tests: Vec<TestCase>) -> Told {
    let told = Told::default();
    let _handle = services.start_run(problem, tests, told.listener());
    settle();
    let mut waited_ms = 0.0;
    while !told.is_over() {
        assert!(waited_ms < LONGEST_WAIT_MS, "the run never ended: {:?}", told.names());
        advance(STEP_MS);
        waited_ms += STEP_MS;
    }
    told
}
