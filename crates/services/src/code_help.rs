use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use serde::Serialize;
use serde_json::value::RawValue;
use source::Diagnostic;

use crate::clangd::{Clangd, Question, Said};
use crate::draft::Draft;
use crate::live_check::LiveCheck;
use crate::{Problem, Services};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Wishes {
    pub clangd: bool,
    pub squiggles: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "state", content = "message", rename_all = "camelCase")]
pub enum Intelligence {
    #[default]
    Off,
    Loading,
    Ready,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum HelpEvent {
    Diagnostics(Vec<Diagnostic>),
    Intelligence(Intelligence),
}

struct Helping {
    itself: Weak<Self>,
    live: LiveCheck,
    clangd: RefCell<Option<Clangd>>,
    intelligence: RefCell<Intelligence>,
    wishes: Cell<Wishes>,
    seen: RefCell<Rc<Draft>>,
    is_held: Cell<bool>,
    is_behind: Cell<bool>,
    tell: Box<dyn Fn(HelpEvent)>,
}

impl Helping {
    fn is_ready(&self) -> bool {
        *self.intelligence.borrow() == Intelligence::Ready
    }

    fn show(&self, found: Vec<Diagnostic>) {
        (self.tell)(HelpEvent::Diagnostics(found));
    }

    fn check_if_needed(&self) {
        self.live.enable(self.wishes.get().squiggles && !self.is_ready());
    }

    fn becomes(&self, intelligence: Intelligence) {
        self.intelligence.replace(intelligence.clone());
        self.check_if_needed();
        (self.tell)(HelpEvent::Intelligence(intelligence));
    }

    fn start_clangd(&self) {
        let itself = self.itself.clone();
        let clangd = Clangd::start(self.seen.borrow().clone(), move |said| {
            if let Some(helping) = itself.upgrade() {
                helping.hear(said);
            }
        });
        self.clangd.replace(Some(clangd));
        self.becomes(Intelligence::Loading);
    }

    fn hear(&self, said: Said) {
        match said {
            Said::Failed(why) => {
                self.clangd.take();
                self.becomes(Intelligence::Failed(why));
            }
            Said::Diagnostics(found) => {
                if !self.is_ready() {
                    self.becomes(Intelligence::Ready);
                }
                if self.wishes.get().squiggles {
                    self.show(found);
                }
            }
        }
    }

    fn follow(&self) {
        let (wants_clangd, is_off) = (self.wishes.get().clangd, *self.intelligence.borrow() == Intelligence::Off);
        if wants_clangd && is_off {
            self.start_clangd();
        } else if !wants_clangd && !is_off {
            self.clangd.take();
            self.becomes(Intelligence::Off);
        }
        self.check_if_needed();
    }

    fn catch_up(&self) {
        if let Some(clangd) = &*self.clangd.borrow() {
            clangd.change(self.seen.borrow().clone());
        }
    }

    fn tell_clangd(&self, before: &Draft) {
        let (clangd, seen) = (self.clangd.borrow(), self.seen.borrow().clone());
        let Some(clangd) = &*clangd else { return };
        let (before, now) = (before.code(), seen.code());
        if now.std != before.std {
            clangd.standard(now.std);
        }
        if now.source == before.source && now.files == before.files {
            return;
        }
        if self.is_held.get() {
            self.is_behind.set(true);
        } else {
            self.catch_up();
        }
    }
}

pub struct CodeHelp(Rc<Helping>);

impl CodeHelp {
    pub fn follow(&self, wishes: Wishes) {
        self.0.wishes.set(wishes);
        self.0.follow();
    }

    pub fn edited(&self, problem: Problem) {
        let draft = Rc::new(Draft::from(problem));
        let before = self.0.seen.replace(Rc::clone(&draft));
        self.0.tell_clangd(&before);
        self.0.live.edited(draft);
    }

    pub fn hold(&self, is_held: bool) {
        if self.0.is_held.replace(is_held) == is_held {
            return;
        }
        self.0.live.hold(is_held);
        if !is_held && self.0.is_behind.take() {
            self.0.catch_up();
        }
    }

    pub fn built(&self, problem: &Problem, found: Vec<Diagnostic>) {
        let seen = self.0.seen.borrow().clone();
        if problem.code() != *seen.code() {
            return;
        }
        if !self.0.is_ready() {
            self.0.show(found);
        }
        self.0.live.known(seen);
    }

    pub fn ask(
        &self,
        question: Question,
        line: u32,
        column: u32,
    ) -> impl Future<Output = Option<Box<RawValue>>> + use<> {
        let clangd = self.0.clangd.borrow();
        let can_answer = self.0.is_ready() && !self.0.is_behind.get();
        let answer = clangd.as_ref().filter(|_| can_answer).map(|clangd| clangd.ask(question, line, column));
        async move { answer?.await.ok()? }
    }
}

impl Services {
    pub fn help(&self, problem: Problem, tell: impl Fn(HelpEvent) + 'static) -> CodeHelp {
        let compiler = Rc::clone(&self.compiler);
        CodeHelp(Rc::new_cyclic(|itself: &Weak<Helping>| {
            let reports_to = itself.clone();
            let live = LiveCheck::start(compiler, move |found| {
                if let Some(helping) = reports_to.upgrade() {
                    helping.show(found);
                }
            });
            live.enable(false);
            Helping {
                itself: itself.clone(),
                live,
                clangd: RefCell::default(),
                intelligence: RefCell::default(),
                wishes: Cell::default(),
                seen: RefCell::new(Rc::new(problem.into())),
                is_held: Cell::default(),
                is_behind: Cell::default(),
                tell: Box::new(tell),
            }
        }))
    }
}
