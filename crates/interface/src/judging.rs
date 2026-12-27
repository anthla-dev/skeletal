use std::collections::BTreeMap;
use std::rc::Rc;

use browser::Task;
use problem::{CaseId, Problem, TestCase};
use services::{Cancel, CaseResult};

use crate::run::Run;
use crate::shared::Shared;

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) enum Opinion {
    #[default]
    Unasked,
    Waiting,
    Given(Shared<CaseResult>),
}

#[derive(Debug)]
struct Inquiry {
    problem: Rc<Problem>,
    test: TestCase,
    opinion: Opinion,
    _question: Task,
}

impl Inquiry {
    fn is_about(&self, now: &Problem) -> bool {
        let rules = |problem: &Problem| {
            let settings = problem.settings;
            (problem.std, settings.checker, settings.time_limit_ms, settings.eps)
        };
        rules(&self.problem) == rules(now)
            && (&self.problem.source, &self.problem.files) == (&now.source, &now.files)
            && now.case(self.test.id) == Some(&self.test)
    }
}

#[derive(Debug, Default)]
pub(crate) struct Judging {
    pub(crate) run: Run,
    pub(crate) running: Option<(u32, Cancel)>,
    pub(crate) runs: u32,
    inquiries: BTreeMap<CaseId, Inquiry>,
}

impl Judging {
    pub(crate) fn stop(&self) {
        if let Some((_, cancel)) = &self.running {
            cancel.cancel();
        }
    }

    pub(crate) fn start_over(&mut self, run: Run) {
        self.stop();
        self.running = None;
        self.run = run;
    }

    pub(crate) fn ask(&mut self, problem: Rc<Problem>, test: TestCase, question: Task) {
        self.inquiries.insert(test.id, Inquiry { problem, test, opinion: Opinion::Waiting, _question: question });
    }

    pub(crate) fn hear_opinion(&mut self, id: CaseId, result: CaseResult) {
        if let Some(inquiry) = self.inquiries.get_mut(&id) {
            inquiry.opinion = Opinion::Given(Shared::new(result));
        }
    }

    pub(crate) fn opinion(&self, id: CaseId) -> Opinion {
        self.inquiries.get(&id).map_or_default(|inquiry| inquiry.opinion.clone())
    }

    pub(crate) fn forget_opinion(&mut self, id: CaseId) {
        self.inquiries.remove(&id);
    }

    pub(crate) fn forget_old_opinions(&mut self, now: &Problem) {
        self.inquiries.retain(|_, inquiry| inquiry.is_about(now));
    }
}
