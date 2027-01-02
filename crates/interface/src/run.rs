use std::collections::BTreeMap;

use judge::{Outcome, Verdict};
use problem::{CaseId, TestCase};
use services::{CaseResult, CompileResult, RunEvent, RunSummary};
use source::Severity;

use crate::shared::Shared;
use crate::words::place;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum CaseState {
    Queued,
    Running,
    Done(Shared<CaseResult>),
}

impl CaseState {
    pub(crate) fn result(&self) -> Option<&Shared<CaseResult>> {
        if let Self::Done(result) = self { Some(result) } else { None }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Phase {
    #[default]
    Idle,
    Compiling,
    Running,
    Sampling,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scope {
    All,
    Failing,
    One(CaseId),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Run {
    pub(crate) phase: Phase,
    pub(crate) cases: BTreeMap<CaseId, CaseState>,
    pub(crate) compile: Option<Shared<CompileResult>>,
    pub(crate) summary: Option<RunSummary>,
    pub(crate) error: Option<String>,
    chosen: Vec<CaseId>,
}

impl Run {
    pub(crate) fn is_busy(&self) -> bool {
        matches!(self.phase, Phase::Compiling | Phase::Running | Phase::Sampling)
    }

    pub(crate) fn result(&self, id: CaseId) -> Option<&Shared<CaseResult>> {
        self.cases.get(&id)?.result()
    }

    fn has_passed(&self, test: &TestCase) -> bool {
        self.result(test.id).is_some_and(|result| result.outcome.verdict.is_accepted())
    }

    pub(crate) fn chosen(&self, tests: &[TestCase], scope: Scope) -> Vec<TestCase> {
        let chosen: Vec<_> = match scope {
            Scope::All => tests.to_vec(),
            Scope::Failing => tests.iter().filter(|test| !self.has_passed(test)).cloned().collect(),
            Scope::One(id) => return tests.iter().filter(|test| test.id == id).cloned().collect(),
        };
        if chosen.is_empty() { tests.to_vec() } else { chosen }
    }

    pub(crate) fn begin(&mut self, chosen: Vec<CaseId>) {
        let mut cases = std::mem::take(&mut self.cases);
        cases.extend(chosen.iter().map(|&id| (id, CaseState::Queued)));
        *self = Self { phase: Phase::Compiling, cases, chosen, ..Self::default() };
    }

    pub(crate) fn hear(&mut self, event: RunEvent) {
        match event {
            RunEvent::Compiled { result } => {
                if result.ok {
                    self.phase = Phase::Running;
                }
                self.compile = Some(Shared::new(result));
            }
            RunEvent::CaseStarted { id } => drop(self.cases.insert(id, CaseState::Running)),
            RunEvent::CaseFinished { result } => {
                self.cases.insert(result.id, CaseState::Done(Shared::new(*result)));
            }
            RunEvent::Sampling => self.phase = Phase::Sampling,
            RunEvent::Sampled { id, hot } => {
                self.phase = Phase::Running;
                if let Some(CaseState::Done(known)) = self.cases.get_mut(&id) {
                    *known = Shared::new(CaseResult { hot, ..CaseResult::clone(known) });
                }
            }
            RunEvent::Finished { summary } => {
                if summary.verdict == Verdict::CompilationError {
                    for (&id, state) in self.cases.iter_mut().filter(|(_, state)| state.result().is_none()) {
                        *state = CaseState::Done(Shared::new(not_compiled(id)));
                    }
                }
                self.summary = Some(summary);
                self.phase = Phase::Done;
            }
            RunEvent::Failed { message } => {
                self.cases.retain(|_, state| state.result().is_some());
                self.error = Some(message);
                self.phase = Phase::Done;
            }
        }
    }

    pub(crate) fn progress(&self) -> (usize, usize) {
        let finished = self.chosen.iter().filter(|&&id| self.result(id).is_some()).count();
        ((finished + 1).min(self.chosen.len()), self.chosen.len())
    }

    pub(crate) fn why_not_compiled(&self) -> Option<String> {
        let compile = self.compile.as_ref().filter(|compile| !compile.ok)?;
        let error = compile.diagnostics.iter().find(|found| found.severity == Severity::Error);
        error
            .map(|error| format!("{}: {}", place(error.file.as_deref(), error.line), error.message))
            .or_else(|| compile.reason.clone())
    }
}

fn not_compiled(id: CaseId) -> CaseResult {
    let outcome = Outcome::only(Verdict::CompilationError, "");
    CaseResult { id, outcome, transcript: None, crash: Vec::new(), hot: Vec::new() }
}

#[cfg(test)]
mod tests {
    use browser::Text;
    use locate::{Place, Span};
    use source::Diagnostic;

    use super::*;

    fn tests<const COUNT: usize>() -> ([CaseId; COUNT], Vec<TestCase>) {
        let tests = [(); COUNT].map(|()| TestCase::new(Text::from("1"), None));
        (tests.each_ref().map(|test| test.id), tests.into())
    }

    fn result(id: CaseId, verdict: Verdict) -> CaseResult {
        CaseResult { outcome: Outcome::only(verdict, ""), ..not_compiled(id) }
    }

    fn finished(id: CaseId, verdict: Verdict) -> RunEvent {
        RunEvent::CaseFinished { result: Box::new(result(id, verdict)) }
    }

    fn built(ok: bool) -> CompileResult {
        CompileResult { ok, cached: false, time_ms: 5.0, output: String::new(), reason: None, diagnostics: Vec::new() }
    }

    fn summary(verdict: Verdict) -> RunEvent {
        let summary =
            RunSummary { verdict, passed: 0, total: 2, max_time_ms: 1.0, max_memory_kb: 1.0, first_failed: None };
        RunEvent::Finished { summary }
    }

    fn play(run: &mut Run, events: impl IntoIterator<Item = RunEvent>) {
        events.into_iter().for_each(|event| run.hear(event));
    }

    fn verdicts(run: &Run) -> Vec<(CaseId, Option<Verdict>)> {
        run.cases.iter().map(|(&id, state)| (id, state.result().map(|result| result.outcome.verdict))).collect()
    }

    #[test]
    fn a_new_run_queues_its_cases_and_keeps_the_verdicts_of_the_others() {
        let ([a, b], _) = tests();
        let mut run = Run::default();
        run.begin(vec![a, b]);
        play(&mut run, [RunEvent::Compiled { result: built(true) }, finished(a, Verdict::Accepted)]);
        run.error = Some("old".into());
        run.begin(vec![b]);
        assert_eq!((run.phase, &run.compile, &run.summary, &run.error), (Phase::Compiling, &None, &None, &None));
        assert_eq!(verdicts(&run), [(a, Some(Verdict::Accepted)), (b, None)]);
        assert!(run.is_busy());
    }

    #[test]
    fn a_run_goes_from_compiling_to_running_to_done() {
        let ([a, b], _) = tests();
        let mut run = Run::default();
        run.begin(vec![a, b]);
        run.hear(RunEvent::Compiled { result: built(true) });
        run.hear(RunEvent::CaseStarted { id: a });
        assert_eq!((run.phase, &run.cases[&a], run.progress()), (Phase::Running, &CaseState::Running, (1, 2)));
        play(&mut run, [finished(a, Verdict::WrongAnswer), RunEvent::CaseStarted { id: b }]);
        assert_eq!(run.progress(), (2, 2));
        play(&mut run, [finished(b, Verdict::TimeLimit), RunEvent::Sampling]);
        assert_eq!((run.phase, run.is_busy()), (Phase::Sampling, true));
        let hot = vec![Span { place: Place { file: None, line: 3, exact: true }, to: 5 }];
        run.cases.remove(&a);
        play(&mut run, [a, b].map(|id| RunEvent::Sampled { id, hot: hot.clone() }));
        assert_eq!((run.phase, run.cases.len()), (Phase::Running, 1));
        assert_eq!((&run.result(b).unwrap().hot, run.result(b).unwrap().outcome.verdict), (&hot, Verdict::TimeLimit));
        run.hear(summary(Verdict::WrongAnswer));
        assert_eq!((run.phase, run.is_busy()), (Phase::Done, false));
    }

    #[test]
    fn no_case_runs_when_the_code_does_not_compile() {
        let ([a, b], _) = tests();
        let mut run = Run::default();
        run.begin(vec![a, b]);
        play(&mut run, [RunEvent::Compiled { result: built(false) }, summary(Verdict::CompilationError)]);
        assert_eq!(verdicts(&run), [a, b].map(|id| (id, Some(Verdict::CompilationError))));
    }

    #[test]
    fn the_cases_that_did_not_finish_have_no_verdict_when_the_run_fails() {
        let ([a, b], _) = tests();
        let mut run = Run::default();
        run.begin(vec![a, b]);
        play(&mut run, [finished(a, Verdict::Accepted), RunEvent::Failed { message: "Error: boom".into() }]);
        assert_eq!((run.phase, run.error.as_deref()), (Phase::Done, Some("Error: boom")));
        assert_eq!(verdicts(&run), [(a, Some(Verdict::Accepted))]);
    }

    #[test]
    fn a_run_has_every_case_or_one_or_those_that_did_not_pass() {
        let ([a, b, c], tests) = tests();
        let chosen = |run: &Run, scope| run.chosen(&tests, scope).iter().map(|test| test.id).collect::<Vec<_>>();
        let mut run = Run::default();
        play(&mut run, [finished(a, Verdict::Accepted), finished(b, Verdict::WrongAnswer)]);
        assert_eq!(chosen(&run, Scope::All), [a, b, c]);
        assert_eq!(chosen(&run, Scope::Failing), [b, c]);
        assert_eq!(chosen(&run, Scope::One(c)), [c]);
        play(&mut run, [finished(b, Verdict::Slow), finished(c, Verdict::Accepted)]);
        assert_eq!(chosen(&run, Scope::Failing), [a, b, c], "every case passed, so all of them run again");
        assert_eq!(chosen(&run, Scope::One(TestCase::empty().id)), []);
    }

    #[test]
    fn a_failed_build_is_explained_by_its_first_error_or_its_reason() {
        let said = |severity, line, message: &str| Diagnostic {
            file: None,
            line,
            column: 5,
            end_line: None,
            end_column: None,
            severity,
            message: message.into(),
        };
        let warning = said(Severity::Warning, 2, "unused variable");
        let error = said(Severity::Error, 7, "use of undeclared identifier 'x'");
        let explained = |ok, reason: Option<&str>, diagnostics: &[&Diagnostic]| {
            let diagnostics = diagnostics.iter().copied().cloned().collect();
            let result = CompileResult { reason: reason.map(Into::into), diagnostics, ..built(ok) };
            Run { compile: Some(Shared::new(result)), ..Run::default() }.why_not_compiled()
        };
        assert_eq!(Run::default().why_not_compiled(), None);
        assert_eq!(explained(true, None, &[&error]), None);
        let first = Some("Line 7: use of undeclared identifier 'x'".into());
        assert_eq!(explained(false, Some("linker failed"), &[&warning, &error]), first);
        let reason = "undefined symbol: solve()";
        assert_eq!(explained(false, Some(reason), &[&warning]), Some(reason.into()));
        assert_eq!(explained(false, None, &[]), None);
    }
}
