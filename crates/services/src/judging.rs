use std::cell::RefCell;
use std::rc::Rc;

use browser::{Bytes, Letter, News, Text, now_ms, shares_memory, spawn, unless};
use common::files::{CHECKER, INTERACTOR, SOURCE};
use common::limits::{LIMITS, kill_after_ms};
use common::text::first_units;
use judge::{Checker, Outcome, Rules, Verdict, judge_run, judge_too_big};
use locate::{Place, Sampling, Span};
use source::read_log;

use crate::events::{CaseResult, CompileResult, RunEvent, RunSummary};
use crate::runs::{Errand, Program, READ_STDOUT, Ran, Speaker, Talk};
use crate::{Problem, Services, TestCase};

const SHOWN_LOG: usize = 256 * 1024;
const MOST_SAMPLING_MS: f64 = 3000.0;
const SAMPLING_GRACE_MS: f64 = 2000.0;
const MS_IN_A_MINUTE: u32 = 60_000;
const CANCELLED: &str = "cancelled";
const NO_SHARED_MEMORY: &str = "an interactive problem needs shared memory, which this browser lacks";

#[derive(Debug, Default)]
struct Helpers {
    checker: Option<Rc<Program>>,
    interactor: Option<Rc<Program>>,
}

fn helper_errand(problem: &Problem, test: &TestCase, output: Letter) -> Errand {
    let file = |contents: Option<&Text>| Letter::Text(contents.map_or_else(|| Text::from(""), Text::as_file));
    Errand {
        files: vec![
            ("input.txt", file(Some(&test.input))),
            ("output.txt", output),
            ("answer.txt", file(test.expected.as_ref())),
        ],
        ..program_errand(problem, Letter::Text(Text::from("")))
    }
}

fn program_errand(problem: &Problem, input: Letter) -> Errand {
    Errand {
        files: Vec::new(),
        input,
        expected: None,
        keep_stdout: READ_STDOUT,
        checker: problem.checker,
        eps: problem.eps,
        sources: problem.sources(),
    }
}

fn case_errand(problem: &Problem, test: &TestCase) -> Errand {
    let errand = program_errand(problem, Letter::Text(test.input.as_file()));
    if problem.checker == Checker::Custom {
        Errand { keep_stdout: LIMITS.output_bytes, ..errand }
    } else {
        Errand { expected: test.expected.clone().map(Letter::Text), ..errand }
    }
}

fn crash_of(verdict: Verdict, program: Ran, helper: Option<Ran>) -> Vec<Place<String>> {
    match verdict {
        Verdict::JudgeError => helper.map_or_default(|helper| helper.crash),
        Verdict::RuntimeError | Verdict::MemoryLimit => program.crash,
        Verdict::OutputLimit => program.crash.into_iter().filter(|place| place.exact).collect(),
        _ => Vec::new(),
    }
}

impl Services {
    async fn compile_helper(&self, problem: &Problem, name: &str, what: &str, mb: f64) -> Result<Rc<Program>, String> {
        let code = problem
            .code_of(name)
            .ok_or_else(|| format!("{what} needs a file named {name}; Settings can make one, below Compare output"))?;
        let compiled = self.compiler.compile(name, code, mb).await;
        compiled.program.clone().ok_or_else(|| {
            let error = read_log(&compiled.log, |_| false).first_error;
            let why = error.or(compiled.reason.as_deref()).map_or_else(String::new, |why| format!(": {why}"));
            format!("{name} did not compile{why}")
        })
    }

    async fn compile_helpers(&self, problem: &Problem) -> Result<Helpers, String> {
        match problem.checker {
            Checker::Custom => {
                let what = "a problem with many right answers";
                let checker = self.compile_helper(problem, CHECKER, what, LIMITS.max_memory_mb.into()).await?;
                Ok(Helpers { checker: Some(checker), interactor: None })
            }
            Checker::Interactive if !shares_memory() => Err(NO_SHARED_MEMORY.into()),
            Checker::Interactive => {
                let what = "an interactive problem";
                let interactor = self.compile_helper(problem, INTERACTOR, what, problem.memory_limit_mb).await?;
                Ok(Helpers { checker: None, interactor: Some(interactor) })
            }
            _ => Ok(Helpers::default()),
        }
    }

    async fn run_checker(&self, checker: &Program, problem: &Problem, test: &TestCase, output: Letter) -> Ran {
        let errand = helper_errand(problem, test, output);
        self.runs.run(checker, &errand, kill_after_ms(LIMITS.max_time_ms.into())).await
    }

    pub(crate) async fn ask_checker(&self, problem: &Problem, test: &TestCase, output: &str) -> Result<Ran, String> {
        let checker = self.compile_helpers(problem).await?.checker.ok_or("the problem has no checker")?;
        let output = Letter::Text(Text::from(output).as_file());
        Ok(self.run_checker(&checker, problem, test, output).await)
    }

    async fn judge_case(&self, problem: &Problem, program: &Program, helpers: &Helpers, test: &TestCase) -> CaseResult {
        let kill_after_ms = kill_after_ms(problem.time_limit_ms);
        let rules = Rules {
            time_limit_ms: problem.time_limit_ms,
            memory_limit_mb: problem.memory_limit_mb,
            checker: problem.checker,
            has_expected: test.expected.is_some(),
        };
        let (ran, mut helper, transcript) = if let Some(interactor) = &helpers.interactor {
            let errands = [
                program_errand(problem, Letter::Text(Text::from(""))),
                helper_errand(problem, test, Letter::Bytes(Bytes::default())),
            ];
            let [errand, of_interactor] = &errands;
            let speakers = [Speaker { program, errand }, Speaker { program: interactor, errand: of_interactor }];
            let Talk { program, interactor, transcript } = self.runs.talk(speakers, kill_after_ms).await;
            (program, Some(interactor), Some(transcript))
        } else {
            (self.runs.measure(program, &case_errand(problem, test), kill_after_ms).await, None, None)
        };
        let mut outcome = judge_run(&rules, &ran.run, helper.as_ref().map(|helper| &helper.run));
        if let (None, Some(checker)) = (&outcome, &helpers.checker) {
            let checked = self.run_checker(checker, problem, test, Letter::Bytes(ran.stdout.clone())).await;
            outcome = judge_run(&rules, &ran.run, Some(&checked.run));
            helper = Some(checked);
        }
        let outcome = outcome.unwrap_or_else(|| Outcome::only(Verdict::JudgeError, "the checker did not decide"));
        let diff = ran.diff.clone().filter(|_| outcome.verdict == Verdict::WrongAnswer);
        let crash = crash_of(outcome.verdict, ran, helper);
        CaseResult { transcript, crash, ..CaseResult::of(test.id.clone(), Outcome { diff, ..outcome }) }
    }

    async fn hot_lines(
        &self,
        problem: &Problem,
        program: &Program,
        test: &TestCase,
        verdict: Verdict,
    ) -> Vec<Span<String>> {
        let for_ms = MOST_SAMPLING_MS.min(2.0 * problem.time_limit_ms);
        let from_ms = if verdict == Verdict::TimeLimit { for_ms / 2.0 } else { 0.0 };
        let sampled = program.sampled(Sampling { from_ms, for_ms });
        let errand = Errand { expected: None, ..case_errand(problem, test) };
        self.runs.measure(&sampled, &errand, for_ms + SAMPLING_GRACE_MS).await.hot
    }
}

struct Judging {
    services: Services,
    problem: Problem,
    tests: Vec<TestCase>,
    results: RefCell<Vec<CaseResult>>,
    tell: Box<dyn Fn(RunEvent)>,
}

impl Judging {
    fn tell(&self, event: RunEvent) {
        (self.tell)(event);
    }

    fn record(&self, result: CaseResult) {
        self.results.borrow_mut().push(result.clone());
        self.tell(RunEvent::CaseFinished { result: Box::new(result) });
    }

    fn finish(&self) {
        let summary = RunSummary::of(&self.results.borrow());
        self.tell(RunEvent::Finished { summary });
    }

    fn cancel(&self) {
        let judged = self.results.borrow().len();
        for test in self.tests.iter().skip(judged) {
            self.record(CaseResult::skipped(test.id.clone(), CANCELLED));
        }
        self.finish();
    }

    async fn compile(&self) -> Option<Rc<Program>> {
        let Problem { memory_limit_mb, .. } = self.problem;
        self.services.runs.prepare();
        let compiled = self.services.compiler.compile(SOURCE, self.problem.code(), memory_limit_mb).await;
        let output = first_units(&compiled.log, SHOWN_LOG);
        let log = read_log(output, |name| self.problem.files.contains_key(name));
        let too_big = log.memory_needed.filter(|_| !compiled.ok).map(|needed| judge_too_big(needed, memory_limit_mb));
        self.tell(RunEvent::Compiled {
            result: CompileResult {
                ok: compiled.ok || too_big.is_some(),
                cached: compiled.cached,
                time_ms: compiled.ms,
                output: output.into(),
                reason: compiled.reason.filter(|_| too_big.is_none()),
                diagnostics: log.messages,
            },
        });
        if let Some(outcome) = too_big {
            for TestCase { id, .. } in &self.tests {
                self.tell(RunEvent::CaseStarted { id: id.clone() });
                self.record(CaseResult::of(id.clone(), outcome.clone()));
            }
            self.finish();
        } else if compiled.program.is_none() {
            self.tell(RunEvent::Finished { summary: RunSummary::not_compiled(self.tests.len()) });
        }
        compiled.program
    }

    async fn judge(&self) -> Result<(), String> {
        let Self { services, problem, tests, .. } = self;
        if tests.is_empty() {
            return Err("no test cases".into());
        }
        if tests.len() > LIMITS.max_cases as usize {
            return Err(format!("at most {} cases per run", LIMITS.max_cases));
        }
        let Some(program) = self.compile().await else { return Ok(()) };
        let helpers = services.compile_helpers(problem).await?;
        let started_at = now_ms();
        let mut looks_for_hot_lines = helpers.interactor.is_none();
        for test in tests {
            let id = || test.id.clone();
            if now_ms() - started_at > LIMITS.run_budget_ms.into() {
                let minutes = LIMITS.run_budget_ms / MS_IN_A_MINUTE;
                let why = format!("not run: a run stops starting new cases after {minutes} minutes");
                self.record(CaseResult::skipped(id(), why));
                continue;
            }
            self.tell(RunEvent::CaseStarted { id: id() });
            let result = services.judge_case(problem, &program, &helpers, test).await;
            let verdict = result.outcome.verdict;
            self.record(result);
            if looks_for_hot_lines && matches!(verdict, Verdict::TimeLimit | Verdict::Slow) {
                looks_for_hot_lines = false;
                self.tell(RunEvent::Sampling);
                let hot = services.hot_lines(problem, &program, test, verdict).await;
                self.tell(RunEvent::Sampled { id: id(), hot });
            }
        }
        self.finish();
        Ok(())
    }
}

#[derive(Debug, Clone, Default)]
pub struct Cancel(Rc<News>);

impl Cancel {
    pub fn cancel(&self) {
        self.0.tell();
    }
}

impl Services {
    pub fn start_run(&self, problem: Problem, tests: Vec<TestCase>, tell: impl Fn(RunEvent) + 'static) -> Cancel {
        let within = |value: f64, least: u32, most: u32| value.clamp(least.into(), most.into());
        let problem = Problem {
            time_limit_ms: within(problem.time_limit_ms, LIMITS.min_time_ms, LIMITS.max_time_ms),
            memory_limit_mb: within(problem.memory_limit_mb, LIMITS.min_memory_mb, LIMITS.max_memory_mb),
            ..problem
        };
        let given = |test: TestCase| TestCase { expected: test.expected.filter(|text| !text.is_blank()), ..test };
        let tests = tests.into_iter().map(given).collect();
        let judging =
            Judging { services: self.clone(), problem, tests, results: RefCell::default(), tell: Box::new(tell) };
        let cancel = Cancel::default();
        let cancelled = Rc::clone(&cancel.0);
        spawn(async move {
            match unless(cancelled.after(0), Box::pin(judging.judge())).await {
                Some(Ok(())) => {}
                Some(Err(message)) => judging.tell(RunEvent::Failed { message }),
                None => judging.cancel(),
            }
        });
        cancel
    }
}
