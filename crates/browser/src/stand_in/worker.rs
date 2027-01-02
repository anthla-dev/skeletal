use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::future::ready;
use std::rc::Rc;

use futures_util::FutureExt;
use futures_util::future::LocalBoxFuture;

use crate::{Heard, Inbox, Kind, Message, Task};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module(String);

impl Module {
    pub fn named(name: &str) -> Self {
        Self(name.into())
    }
}

pub async fn load_runner() -> Option<Module> {
    HAS_RUNNER.set(HAS_RUNNER.get() || super::is_online());
    ready(HAS_RUNNER.get().then(|| Module::named("runner"))).await
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Count {
    pub started: usize,
    pub stopped: usize,
}

type Script = Rc<dyn Fn(Inside) -> LocalBoxFuture<'static, ()>>;

thread_local! {
    static HAS_RUNNER: Cell<bool> = const { Cell::new(false) };
    static SCRIPTS: RefCell<BTreeMap<Kind, Script>> = const { RefCell::new(BTreeMap::new()) };
    static COUNTS: RefCell<BTreeMap<Kind, Count>> = const { RefCell::new(BTreeMap::new()) };
}

pub fn script<F: Future<Output = ()> + 'static>(kind: Kind, work: impl Fn(Inside) -> F + 'static) {
    let script: Script = Rc::new(move |inside| work(inside).boxed_local());
    SCRIPTS.with_borrow_mut(|scripts| scripts.insert(kind, script));
}

pub fn count(kind: Kind) -> Count {
    COUNTS.with_borrow(|counts| counts.get(&kind).copied().unwrap_or_default())
}

#[derive(Debug, Clone)]
pub struct Inside {
    heard: Rc<Inbox<Message>>,
    said: Rc<Inbox<Heard>>,
}

impl Inside {
    pub async fn hear(&self) -> Message {
        self.heard.take().await
    }

    pub fn say(&self, message: impl Into<Message>) {
        self.said.put(Heard::Said(message.into()));
    }

    pub fn fail(&self, why: &str) {
        self.said.put(Heard::Failed(why.into()));
    }
}

#[derive(Debug)]
pub struct Worker {
    kind: Kind,
    inside: Inside,
    _work: Option<Task>,
}

impl Worker {
    pub fn start(kind: Kind) -> Self {
        COUNTS.with_borrow_mut(|counts| counts.entry(kind).or_default().started += 1);
        let inside = Inside { heard: Rc::default(), said: Rc::default() };
        let script = SCRIPTS.with_borrow(|scripts| scripts.get(&kind).cloned());
        let work = script.map(|script| Task::start(script(inside.clone())));
        Self { kind, inside, _work: work }
    }

    pub fn post(&self, message: Message) {
        self.inside.heard.put(message);
    }

    pub fn is_silent(&self) -> bool {
        self.inside.said.is_empty()
    }

    pub async fn hear(&self) -> Heard {
        self.inside.said.take().await
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = COUNTS.try_with(|counts| counts.borrow_mut().entry(self.kind).or_default().stopped += 1);
    }
}
