use std::cell::OnceCell;

use source::Code;

use crate::Problem;

#[derive(Debug)]
pub(crate) struct Draft {
    problem: Problem,
    code: OnceCell<Code>,
}

impl From<Problem> for Draft {
    fn from(problem: Problem) -> Self {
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
