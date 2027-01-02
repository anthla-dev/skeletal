use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::future::pending;
use std::pin::pin;
use std::rc::Rc;

use browser::{Heard, Kind, Memory, Message, News, Worker, is_online, runs_exceptions, sleep, unless, within};
use common::files::SOURCE;
use common::limits::WAITS_MS;
use serde::{Deserialize, Serialize};
use source::Code;
use toolchain::Order;

use crate::runs::Program;
use crate::to_json;
use crate::turns::Turns;

const LONGEST_MS: f64 = 60_000.0;
const MOST_KEPT: usize = 16;
const TOO_OLD: &str =
    "this browser is too old for try, catch and throw; Chrome 137, Firefox 131 and Safari 18.4 can run them";
const TOO_LONG: &str = "compiling took longer than 60 s";
const NOT_LOADED: &str = "couldn’t load the compiler. Check your connection, then try again.";
const CRASHED: &str = "the compiler worker crashed";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Request {
    order: Order,
    only_if_kept: bool,
}

#[derive(Debug, Deserialize)]
struct Answer {
    #[serde(flatten)]
    built: toolchain::Built,
    ms: f64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Said {
    Loads,
    Compiles { is_quick: bool },
    Built(Answer),
}

#[derive(Debug, Clone)]
pub(crate) struct Compiled {
    pub(crate) ok: bool,
    pub(crate) log: String,
    pub(crate) ms: f64,
    pub(crate) reason: Option<String>,
    pub(crate) program: Option<Rc<Program>>,
    pub(crate) cached: bool,
}

impl Compiled {
    fn failed(reason: impl Into<String>, ms: f64) -> Self {
        Self { ok: false, log: String::new(), ms, reason: Some(reason.into()), program: None, cached: false }
    }

    fn answered(Answer { built, ms }: Answer, linked: Option<Memory>) -> Self {
        let toolchain::Built { ok, log, reason } = built;
        Self { ok, log, ms, reason, program: linked.map(|linked| Rc::new(Program::new(linked))), cached: false }
    }
}

enum Step {
    Loads,
    Compiles { is_quick: bool },
    Ended(Compiled),
}

#[derive(Debug)]
struct Clang {
    worker: Worker,
    has_answered: Cell<bool>,
}

#[derive(Debug)]
struct Kept {
    order: Order,
    compiled: Compiled,
}

#[derive(Debug, Default)]
pub(crate) struct Compiler {
    turns: Turns,
    asked_for: News,
    loaded: RefCell<Vec<Message>>,
    resting: RefCell<Option<Clang>>,
    kept: RefCell<VecDeque<Kept>>,
}

impl Compiler {
    pub(crate) fn is_used(&self) -> bool {
        !self.turns.is_free() || self.resting.borrow().is_some()
    }

    fn clang(&self) -> Clang {
        let resting = self.resting.take().filter(|clang| clang.worker.is_silent());
        resting.unwrap_or_else(|| {
            let worker = Worker::start(Kind::Compile);
            for part in self.loaded.borrow().iter().cloned() {
                worker.post(part);
            }
            Clang { worker, has_answered: Cell::new(false) }
        })
    }

    async fn step(&self, clang: &Clang) -> Step {
        loop {
            let message = match clang.worker.hear().await {
                Heard::Said(message) => message,
                Heard::Failed(why) => {
                    let silent = if clang.has_answered.get() { CRASHED } else { NOT_LOADED };
                    return Step::Ended(Compiled::failed(if why.is_empty() { silent.into() } else { why }, 0.0));
                }
            };
            clang.has_answered.set(true);
            if message.module.is_some() {
                self.loaded.borrow_mut().push(message);
                continue;
            }
            return match serde_json::from_str(&message.text) {
                Ok(Said::Loads) => Step::Loads,
                Ok(Said::Compiles { is_quick }) => Step::Compiles { is_quick },
                Ok(Said::Built(answer)) => Step::Ended(Compiled::answered(answer, message.memories.into_iter().next())),
                Err(error) => Step::Ended(Compiled::failed(error.to_string(), 0.0)),
            };
        }
    }

    async fn carry_out(&self, request: &Request, is_given_up: impl Future<Output = ()>) -> Option<Compiled> {
        let clang = self.clang();
        clang.worker.post(to_json(request).into());
        let mut is_given_up = pin!(is_given_up);
        let mut step = Step::Loads;
        let compiled = loop {
            step = match step {
                Step::Loads => self.step(&clang).await,
                Step::Compiles { is_quick } => {
                    let next = within(LONGEST_MS, self.step(&clang));
                    let next = if is_quick { next.await } else { unless(is_given_up.as_mut(), next).await? };
                    next.unwrap_or_else(|| Step::Ended(Compiled::failed(TOO_LONG, LONGEST_MS)))
                }
                Step::Ended(compiled) => break compiled,
            };
        };
        if compiled.reason.is_none() {
            self.resting.replace(Some(clang));
        }
        Some(compiled)
    }

    async fn build(&self, request: &Request) -> Compiled {
        let mut waits = WAITS_MS.into_iter();
        loop {
            let built = self.carry_out(request, pending()).await;
            let compiled = built.unwrap_or_else(|| Compiled::failed(CRASHED, 0.0));
            let is_there = compiled.reason.as_deref() != Some(NOT_LOADED) || !is_online();
            match waits.next().filter(|_| !is_there) {
                Some(ms) => sleep(ms.into()).await,
                None => return compiled,
            }
        }
    }

    fn kept(&self, order: &Order) -> Option<Compiled> {
        let kept = self.kept.borrow();
        kept.iter().find(|kept| kept.order == *order).map(|kept| kept.compiled.clone())
    }

    fn keep(&self, order: Order, compiled: &Compiled) {
        if !compiled.ok {
            return;
        }
        let mut kept = self.kept.borrow_mut();
        kept.push_back(Kept { order, compiled: Compiled { ms: 0.0, cached: true, ..compiled.clone() } });
        if kept.len() > MOST_KEPT {
            kept.pop_front();
        }
    }

    async fn compile_order(&self, order: Order, only_if_kept: bool) -> Compiled {
        self.asked_for.tell();
        let turn = self.turns.join();
        if let Some(compiled) = self.kept(&order) {
            return compiled;
        }
        turn.comes().await;
        if let Some(compiled) = self.kept(&order) {
            return compiled;
        }
        let request = Request { order, only_if_kept };
        let compiled = self.build(&request).await;
        self.keep(request.order, &compiled);
        compiled
    }

    pub(crate) async fn compile(&self, name: &str, code: Code, memory_limit_mb: f64) -> Compiled {
        if code.has(|facts| facts.uses_exceptions) && !runs_exceptions() {
            return Compiled::failed(TOO_OLD, 0.0);
        }
        let program = toolchain::Program { name: name.into(), code };
        self.compile_order(Order::Build { program, memory_limit_mb }, false).await
    }

    pub(crate) async fn compile_if_kept(&self, code: Code, memory_limit_mb: f64) -> Compiled {
        let program = toolchain::Program { name: SOURCE.into(), code };
        self.compile_order(Order::Build { program, memory_limit_mb }, true).await
    }

    pub(crate) async fn check(&self, code: Code) -> Option<Compiled> {
        let asked_for = self.asked_for.count();
        let turn = self.turns.join();
        turn.comes().await;
        if self.asked_for.count() != asked_for {
            return None;
        }
        let order = Order::Check(toolchain::Program { name: SOURCE.into(), code });
        self.carry_out(&Request { order, only_if_kept: false }, self.asked_for.after(asked_for)).await
    }
}
