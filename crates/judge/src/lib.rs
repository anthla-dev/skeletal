#![forbid(unsafe_code)]

mod compare;
mod diff;
mod failure;
mod native;
mod outcome;
mod settings;
mod verdict;

pub use compare::{Checker, Comparison, compare};
pub use diff::{DiffRow, DiffWindow, window};
pub use native::{Case, Opinion, judge_answer};
pub use outcome::{Outcome, Run, judge_run, judge_too_big};
pub use settings::{DEFAULT_SETTINGS, Settings};
pub use verdict::{Ran, Rules, Trap, TrapKind, Verdict};
