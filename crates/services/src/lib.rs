#![forbid(unsafe_code)]

mod clangd;
mod code_help;
mod compiler;
mod draft;
mod early_start;
mod events;
mod explorer;
mod gcc;
mod judging;
mod live_check;
mod problem;
mod runs;
mod turns;

use std::rc::Rc;

use serde::Serialize;

use compiler::Compiler;
use runs::Runs;

pub use clangd::Question;
pub use code_help::{CodeHelp, HelpEvent, Intelligence, Wishes};
pub use events::{CaseResult, CompileResult, RunEvent, RunSummary};
pub use explorer::ask_explorer;
pub use judging::Cancel;
pub use problem::{Problem, TestCase};

#[derive(Debug, Clone, Default)]
pub struct Services {
    compiler: Rc<Compiler>,
    runs: Runs,
}

fn to_json(value: &impl Serialize) -> String {
    #[expect(clippy::expect_used, reason = "every value here has names as keys and no writer that can fail")]
    serde_json::to_string(value).expect("this has no JSON")
}
