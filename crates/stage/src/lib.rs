#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::panic)]

use std::cell::RefCell;
use std::rc::Rc;

use browser::stand_in::{Inside, script};
use browser::{Kind, Letter, Memory, Message, Module, sleep};
use judge::{Comparison, DiffWindow, End};
use locate::{Place, Span};
use sandbox::{Job, Report, Said};
use serde::Deserialize;
use serde_json::json;
use toolchain::{Order, Program};

pub type List<T> = Rc<RefCell<Vec<T>>>;

pub fn take<T>(list: &List<T>) -> Vec<T> {
    list.borrow_mut().split_off(0)
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    pub order: Order,
    pub only_if_kept: bool,
}

impl Request {
    pub fn program(&self) -> &Program {
        match &self.order {
            Order::Check(program) | Order::Build { program, .. } => program,
            other => panic!("the page never asks for {other:?}"),
        }
    }

    pub fn source(&self) -> String {
        self.program().code.source.clone()
    }

    pub fn is_check(&self) -> bool {
        matches!(self.order, Order::Check(_))
    }
}

#[derive(Debug, Clone, Default)]
pub struct Clang {
    pub is_slow: bool,
    pub ms: f64,
    pub log: String,
    pub reason: Option<String>,
}

pub fn takes(ms: f64) -> Clang {
    Clang { ms, ..Clang::default() }
}

pub fn says(log: &str) -> Clang {
    Clang { log: log.into(), ..takes(100.0) }
}

fn answer(inside: &Inside, request: &Request, Clang { ms, log, reason, .. }: Clang) {
    let ok = reason.is_none() && !log.contains("error:");
    let is_made = ok && !request.is_check();
    let linked = is_made.then(|| Memory::from(request.source().as_bytes()));
    let built = json!({ "built": { "ok": ok, "log": log, "ms": ms, "reason": reason } });
    inside.say(Message { memories: linked.into_iter().collect(), ..built.to_string().into() });
}

pub fn clang(act: impl Fn(&Request) -> Clang + 'static) -> List<Request> {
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
                inside.say(json!({ "compiles": { "isQuick": !clang.is_slow } }).to_string());
                sleep(clang.ms).await;
                answer(&inside, &request, clang);
            }
        }
    });
    asked
}

#[derive(Debug, Clone)]
pub struct Asked {
    pub job: Job,
    pub program: String,
    pub copy: Option<Module>,
    pub pipes: Vec<Memory>,
    pub files: Vec<String>,
    pub input: String,
    pub expected: String,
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

    pub fn number(&self) -> f64 {
        self.input.trim().parse().unwrap()
    }
}

#[derive(Debug, Clone)]
pub struct Act {
    pub ms: f64,
    pub end: End,
    pub stdout: String,
    pub stderr: String,
    pub check: Option<Comparison>,
    pub diff: Option<DiffWindow>,
    pub crash: Vec<Place<String>>,
    pub hot: Vec<Span<String>>,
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
    pub fn prints(stdout: &str) -> Self {
        Self { stdout: stdout.into(), ..Self::default() }
    }

    pub fn takes(ms: f64) -> Self {
        Self { ms, ..Self::default() }
    }

    pub fn ends(end: End) -> Self {
        Self { end, ..Self::default() }
    }

    fn judged(self, asked: &Asked) -> Self {
        let Job { checker, eps, has_expected, .. } = asked.job;
        if self.check.is_some() || !has_expected {
            return self;
        }
        let check = judge::compare(checker, eps, &asked.expected, &self.stdout);
        let diff = || judge::window(&asked.expected, &self.stdout, check.expected_line, check.actual_line);
        Self { diff: (!check.ok).then(diff), check: Some(check), ..self }
    }

    pub fn report(self) -> Message {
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

pub fn say(inside: &Inside, said: &Said<String>) {
    inside.say(serde_json::to_string(said).unwrap());
}

pub fn runner<F: Future<Output = ()> + 'static>(act: impl Fn(Inside, Asked) -> F + 'static) -> List<Asked> {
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

pub fn programs(act: impl Fn(&Asked) -> Act + 'static) -> List<Asked> {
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

pub fn quick_compiler() -> List<Request> {
    clang(|_| takes(100.0))
}
