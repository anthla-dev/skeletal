use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use browser::stand_in::{Inside, advance, script, settle};
use browser::{Kind, Letter, Memory, Message, Module, sleep};
use judge::{Checker, Comparison, DiffWindow, End, Verdict};
use locate::{Place, Span};
use sandbox::{Job, Report, Said};
use serde::Deserialize;
use serde_json::json;
use services::{CaseResult, Problem, RunEvent, RunSummary, Services, TestCase};
use source::Standard;
use toolchain::Order;

pub(crate) type List<T> = Rc<RefCell<Vec<T>>>;

pub(crate) fn take<T>(list: &List<T>) -> Vec<T> {
    list.borrow_mut().split_off(0)
}

pub(crate) fn problem(source: &str) -> Problem {
    Problem {
        std: Standard::Cpp23,
        source: source.into(),
        files: BTreeMap::new(),
        time_limit_ms: 1000.0,
        memory_limit_mb: 256.0,
        checker: Checker::Tokens,
        eps: 1e-6,
    }
}

pub(crate) fn with_files(problem: Problem, files: &[(&str, &str)]) -> Problem {
    Problem { files: files.iter().map(|&(name, text)| (name.into(), text.into())).collect(), ..problem }
}

pub(crate) fn cases(all: &[(&str, &str)]) -> Vec<TestCase> {
    let case = |(place, &(input, expected)): (usize, &(&str, &str))| TestCase {
        id: format!("c{place}"),
        input: input.into(),
        expected: (!expected.is_empty()).then(|| expected.into()),
    };
    all.iter().enumerate().map(case).collect()
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Request {
    pub(crate) order: Order,
    pub(crate) only_if_kept: bool,
}

impl Request {
    pub(crate) fn program(&self) -> &toolchain::Program {
        match &self.order {
            Order::Check(program) | Order::Build { program, .. } => program,
            other => panic!("the page never asks for {other:?}"),
        }
    }

    pub(crate) fn source(&self) -> String {
        self.program().code.source.clone()
    }

    pub(crate) fn is_check(&self) -> bool {
        matches!(self.order, Order::Check(_))
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Clang {
    pub(crate) is_slow: bool,
    pub(crate) ms: f64,
    pub(crate) log: String,
    pub(crate) reason: Option<String>,
}

pub(crate) fn takes(ms: f64) -> Clang {
    Clang { ms, ..Clang::default() }
}

pub(crate) fn says(log: &str) -> Clang {
    Clang { log: log.into(), ..takes(100.0) }
}

fn answer(inside: &Inside, request: &Request, Clang { ms, log, reason, .. }: Clang) {
    let ok = reason.is_none() && !log.contains("error:");
    let is_made = ok && !request.is_check();
    let linked = is_made.then(|| Memory::from(request.source().as_bytes()));
    let built = json!({ "built": { "ok": ok, "log": log, "ms": ms, "reason": reason } });
    inside.say(Message { memories: linked.into_iter().collect(), ..built.to_string().into() });
}

pub(crate) fn clang(act: impl Fn(&Request) -> Clang + 'static) -> List<Request> {
    let asked = List::default();
    let (noted, act) = (Rc::clone(&asked), Rc::new(act));
    script(Kind::Compile, move |inside| {
        let (noted, act) = (Rc::clone(&noted), Rc::clone(&act));
        async move {
            let mut has_clang = false;
            loop {
                let message = inside.hear().await;
                if message.module.is_some() {
                    has_clang = true;
                    continue;
                }
                let request: Request = serde_json::from_str(&message.text).unwrap();
                noted.borrow_mut().push(request.clone());
                if !has_clang {
                    has_clang = true;
                    inside.say(Module::named("clang"));
                }
                let clang = act(&request);
                inside.say(json!({ "isQuick": !clang.is_slow }).to_string());
                sleep(clang.ms).await;
                answer(&inside, &request, clang);
            }
        }
    });
    asked
}

#[derive(Debug, Clone)]
pub(crate) struct Asked {
    pub(crate) job: Job,
    pub(crate) program: String,
    pub(crate) copy: Option<Module>,
    pub(crate) pipes: Vec<Memory>,
    pub(crate) files: Vec<String>,
    pub(crate) input: String,
    pub(crate) expected: String,
}

fn read(letter: &Letter) -> String {
    match letter {
        Letter::Text(text) => text.read(),
        Letter::Bytes(bytes) => String::from_utf8(bytes.first(u32::MAX)).unwrap(),
    }
}

impl Asked {
    fn new(order: &Message) -> Self {
        let job: Job = serde_json::from_str(&order.text).unwrap();
        let mut letters: Vec<_> = order.letters.iter().map(read).collect();
        let (expected, input) = (letters.pop().unwrap(), letters.pop().unwrap());
        assert_eq!(job.file_names.len(), letters.len());
        let (linked, pipes) = order.memories.split_first().unwrap();
        let program = String::from_utf8(linked.bytes()).unwrap();
        Self { job, program, copy: order.module.clone(), pipes: pipes.to_vec(), files: letters, input, expected }
    }

    pub(crate) fn number(&self) -> f64 {
        self.input.trim().parse().unwrap()
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Act {
    pub(crate) ms: f64,
    pub(crate) end: End,
    pub(crate) stdout: String,
    pub(crate) stderr: String,
    pub(crate) check: Option<Comparison>,
    pub(crate) diff: Option<DiffWindow>,
    pub(crate) crash: Vec<Place<String>>,
    pub(crate) hot: Vec<Span<String>>,
}

impl Default for Act {
    fn default() -> Self {
        Self {
            ms: 1.0,
            end: End::Exited(0),
            stdout: String::new(),
            stderr: String::new(),
            check: None,
            diff: None,
            crash: Vec::new(),
            hot: Vec::new(),
        }
    }
}

impl Act {
    pub(crate) fn prints(stdout: &str) -> Self {
        Self { stdout: stdout.into(), ..Self::default() }
    }

    pub(crate) fn takes(ms: f64) -> Self {
        Self { ms, ..Self::default() }
    }

    pub(crate) fn ends(end: End) -> Self {
        Self { end, ..Self::default() }
    }

    fn judged(self, asked: &Asked) -> Self {
        let Job { checker, eps, has_expected, .. } = asked.job;
        let check = has_expected.then(|| judge::compare(checker, eps, &asked.expected, &self.stdout));
        Self { check: self.check.or(check), ..self }
    }

    pub(crate) fn report(self) -> Message {
        let Self { ms, end, stdout, stderr, check, diff, crash, hot } = self;
        let report = Report {
            end,
            stdout_bytes: stdout.len(),
            check,
            diff,
            wall_ms: ms,
            memory_bytes: 0.0,
            crash,
            hot: Vec::<Span<String>>::new(),
        };
        let said = if hot.is_empty() { Said::Report(report) } else { Said::Sampled(hot) };
        let printed = [stdout, stderr].map(|text| Letter::Bytes(text.as_bytes().into()));
        Message { letters: printed.into(), ..serde_json::to_string(&said).unwrap().into() }
    }
}

pub(crate) fn say(inside: &Inside, said: &Said<String>) {
    inside.say(serde_json::to_string(said).unwrap());
}

pub(crate) fn runner<F: Future<Output = ()> + 'static>(act: impl Fn(Inside, Asked) -> F + 'static) -> List<Asked> {
    let asked = List::default();
    let (noted, act) = (Rc::clone(&asked), Rc::new(act));
    script(Kind::Run, move |inside| {
        let (noted, act) = (Rc::clone(&noted), Rc::clone(&act));
        async move {
            assert_eq!(inside.hear().await.module, Some(Module::named("runner")));
            loop {
                let ordered = Asked::new(&inside.hear().await);
                noted.borrow_mut().push(ordered.clone());
                act(inside.clone(), ordered).await;
            }
        }
    });
    asked
}

pub(crate) fn programs(act: impl Fn(&Asked) -> Act + 'static) -> List<Asked> {
    runner(move |inside, asked| {
        let act = act(&asked).judged(&asked);
        async move {
            if asked.copy.is_none() {
                let depth = if asked.job.is_deep { "deep" } else { "plain" };
                inside.say(Module::named(&format!("{depth} copy of {}", asked.program)));
            }
            say(&inside, &Said::Started);
            sleep(act.ms).await;
            say(&inside, &Said::Finished);
            inside.say(act.report());
        }
    })
}

pub(crate) fn quick_compiler() -> List<Request> {
    clang(|_| takes(100.0))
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

    pub(crate) fn names(&self) -> Vec<String> {
        let name = |event: &RunEvent| serde_json::to_value(event).unwrap()["type"].as_str().unwrap().into();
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
