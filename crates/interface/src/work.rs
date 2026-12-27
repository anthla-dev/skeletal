use std::rc::Rc;

use browser::{Task, Text};
use problem::Problem;

use crate::run::Run;
use crate::tabs::Tabs;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Previous {
    pub(crate) problem: Rc<Problem>,
    pub(crate) tabs: Tabs,
    pub(crate) run: Run,
}

#[derive(Debug)]
pub(crate) struct Work {
    pub(crate) problem: Rc<Problem>,
    pub(crate) previous: Option<Previous>,
    pub(crate) generation: u32,
    pub(crate) on_disk: Option<Rc<Problem>>,
    pub(crate) picking: Option<Task>,
    pub(crate) says_later: Option<Task>,
}

impl Work {
    pub(crate) fn new(problem: Rc<Problem>, previous: Option<Rc<Problem>>) -> Self {
        let previous = previous.map(|problem| Previous { problem, tabs: Tabs::default(), run: Run::default() });
        Self { problem, previous, generation: 0, on_disk: None, picking: None, says_later: None }
    }

    pub(crate) fn is_as_on_disk(&self) -> bool {
        self.on_disk.as_ref().is_some_and(|on_disk| Rc::ptr_eq(on_disk, &self.problem))
    }

    pub(crate) fn edit(&mut self, change: impl FnOnce(&mut Problem)) {
        change(Rc::make_mut(&mut self.problem));
    }

    pub(crate) fn previous_name(&self) -> &str {
        let name = self.previous.as_ref().map_or("", |previous| common::text::trim(&previous.problem.name));
        if name.is_empty() { "the problem you had before" } else { name }
    }

    pub(crate) fn is_new(&self, starting_code: &str) -> bool {
        self.problem.is_new(&Text::from(starting_code))
    }
}
