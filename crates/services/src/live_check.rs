use std::cell::RefCell;
use std::rc::Rc;

use browser::{News, Task, sleep, unless};
use common::limits::LIMITS;
use source::{Diagnostic, read_log};

use crate::compiler::Compiler;
use crate::draft::Draft;

#[derive(Debug, Default)]
struct State {
    wanted: Option<Rc<Draft>>,
    done: Option<Rc<Draft>>,
    is_held: bool,
    is_off: bool,
    last_ms: f64,
}

impl State {
    fn is_quiet(&self) -> bool {
        self.is_held || self.is_off
    }

    fn next(&self) -> Option<Rc<Draft>> {
        let is_done = |wanted: &Rc<Draft>| self.done.as_ref().is_some_and(|done| Rc::ptr_eq(done, wanted));
        self.wanted.clone().filter(|wanted| !self.is_quiet() && !is_done(wanted))
    }
}

#[derive(Debug, Default)]
struct Checking {
    state: RefCell<State>,
    changes: News,
}

impl Checking {
    async fn check_next(&self, compiler: &Compiler, report: &impl Fn(Vec<Diagnostic>)) {
        let seen = self.changes.count();
        let Some(draft) = self.state.borrow().next() else { return self.changes.after(seen).await };
        let pause_ms = self.state.borrow().last_ms.max(LIMITS.check_pause_ms.into());
        if unless(self.changes.after(seen), sleep(pause_ms)).await.is_none() {
            return;
        }
        if self.state.borrow().done.as_ref() == Some(&draft) {
            self.state.borrow_mut().done = Some(draft);
            return;
        }
        let Some(checked) = compiler.check(draft.code().clone()).await else { return };
        let is_wanted = {
            let mut state = self.state.borrow_mut();
            if state.is_quiet() {
                return;
            }
            state.last_ms = checked.ms;
            state.done = Some(Rc::clone(&draft));
            state.wanted == state.done
        };
        if is_wanted && checked.reason.is_none() {
            report(read_log(&checked.log, |name| draft.code().files.contains_key(name)).messages);
        }
    }
}

#[derive(Debug)]
pub(crate) struct LiveCheck {
    checking: Rc<Checking>,
    _work: Task,
}

impl LiveCheck {
    pub(crate) fn start(compiler: Rc<Compiler>, report: impl Fn(Vec<Diagnostic>) + 'static) -> Self {
        let checking = Rc::new(Checking::default());
        let worked_on = Rc::clone(&checking);
        let work = Task::start(async move {
            loop {
                worked_on.check_next(&compiler, &report).await;
            }
        });
        Self { checking, _work: work }
    }

    fn change(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.checking.state.borrow_mut());
        self.checking.changes.tell();
    }

    pub(crate) fn edited(&self, draft: Rc<Draft>) {
        self.change(|state| state.wanted = Some(draft));
    }

    pub(crate) fn known(&self, draft: Rc<Draft>) {
        self.change(|state| state.done = Some(draft));
    }

    pub(crate) fn hold(&self, is_held: bool) {
        self.change(|state| state.is_held = is_held);
    }

    pub(crate) fn enable(&self, is_on: bool) {
        if self.checking.state.borrow().is_off == is_on {
            self.change(|state| state.is_off = !is_on);
        }
    }
}
