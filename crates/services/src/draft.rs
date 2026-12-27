use std::cell::OnceCell;
use std::rc::Rc;

use problem::Problem;
use source::Code;

#[derive(Debug)]
pub(crate) struct Draft {
    problem: Rc<Problem>,
    code: OnceCell<Code>,
}

impl From<Rc<Problem>> for Draft {
    fn from(problem: Rc<Problem>) -> Self {
        Self { problem, code: OnceCell::new() }
    }
}

impl Draft {
    pub(crate) fn code(&self) -> &Code {
        self.code.get_or_init(|| self.problem.code())
    }
}

impl PartialEq for Draft {
    fn eq(&self, other: &Self) -> bool {
        self.code() == other.code()
    }
}

impl Eq for Draft {}
