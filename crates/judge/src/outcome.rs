use common::limits::{LIMITS, MB, program_memory_kb, stack_mb};
use common::number::show;
use common::text::{first_units, last_units, output, units};
use serde::Serialize;

use crate::compare::Checker;
use crate::diff::DiffWindow;
use crate::verdict::{Judged, Ran, Rules, Verdict, decide};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub verdict: Verdict,
    pub reason: String,
    #[cfg_attr(feature = "typescript", ts(optional = nullable))]
    pub check_message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_kb: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stdout: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stdout_bytes: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stdout_truncated: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stderr: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stderr_truncated: Option<bool>,
    #[cfg_attr(feature = "typescript", ts(optional = nullable))]
    pub diff: Option<DiffWindow>,
}

impl From<Judged> for Outcome {
    fn from(judged: Judged) -> Self {
        let Judged { verdict, reason, check_message } = judged;
        Self {
            verdict,
            reason,
            check_message,
            time_ms: None,
            memory_kb: None,
            stdout: None,
            stdout_bytes: None,
            stdout_truncated: None,
            stderr: None,
            stderr_truncated: None,
            diff: None,
        }
    }
}

impl Outcome {
    pub(crate) fn printing(self, stdout: &str, stdout_bytes: usize, stderr: &str) -> Self {
        let (most_stdout, most_stderr) = (LIMITS.shown_stdout_chars as usize, LIMITS.shown_stderr_chars as usize);
        let end = last_units(stderr, most_stderr);
        let is_cut = end.len() < stderr.len();
        Self {
            stdout: Some(first_units(stdout, most_stdout).into()),
            stdout_bytes: Some(stdout_bytes),
            stdout_truncated: Some(units(stdout) > most_stdout || stdout.len() < stdout_bytes),
            stderr: Some(if is_cut { format!("…{end}") } else { end.into() }),
            stderr_truncated: Some(is_cut),
            ..self
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub ran: Ran,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

impl Run {
    pub(crate) fn of_a_helper(&self, checker: Checker) -> Ran {
        let is_silent = checker == Checker::Custom && self.stderr.is_empty();
        let said = output(if is_silent { &self.stdout } else { &self.stderr });
        Ran { said: said.into_owned(), ..self.ran.clone() }
    }
}

pub fn judge_too_big(memory_needed: u32, memory_limit_mb: f64) -> Outcome {
    let need_mb = (f64::from(memory_needed) / f64::from(MB)).ceil() - stack_mb(memory_limit_mb);
    let reason = format!(
        "global and static data need about {} MB, more than the {} MB limit (large global arrays)",
        show(need_mb),
        show(memory_limit_mb)
    );
    let judged = Judged::new(Verdict::MemoryLimit, reason);
    Outcome { time_ms: Some(0.0), memory_kb: Some(need_mb * 1024.0), ..judged.into() }
}

pub fn judge_run(rules: &Rules, program: Run, helper: Option<&Run>) -> Option<Outcome> {
    let Run { ran, stdout, stderr } = program;
    let ran = Ran { said: output(&stderr).into_owned(), ..ran };
    let helper = helper.map(|helper| helper.of_a_helper(rules.checker));
    let judged = decide(rules, &ran, helper.as_ref())?;
    let outcome = Outcome {
        time_ms: Some(ran.wall_ms),
        memory_kb: Some(program_memory_kb(ran.memory_bytes, rules.memory_limit_mb)),
        ..Outcome::from(judged)
    };
    Some(outcome.printing(&output(&stdout), ran.stdout_bytes, &ran.said))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verdict::tests::{RULES, ran};

    fn run(exit: i32, stdout: &str, stderr: &str) -> Run {
        let ran = Ran { exit, stdout_bytes: stdout.len(), ..ran() };
        Run { ran, stdout: stdout.into(), stderr: stderr.into() }
    }

    #[test]
    fn a_checker_that_used_only_standard_output_is_heard_there() {
        let message = |checker, helper: &Run| {
            let rules = Rules { checker, ..RULES };
            judge_run(&rules, run(0, "", ""), Some(helper)).unwrap().check_message
        };
        assert_eq!(message(Checker::Custom, &run(0, "debug", "ok")).as_deref(), Some("ok"));
        assert_eq!(message(Checker::Custom, &run(0, "fine", "")).as_deref(), Some("fine"));
        assert_eq!(message(Checker::Interactive, &run(0, "? 5", "")), None);
    }

    #[test]
    fn global_arrays_too_big_for_the_limit_are_a_memory_limit_before_anything_runs() {
        let outcome = judge_too_big(420 * MB + 5, 64.0);
        assert_eq!((outcome.verdict, outcome.memory_kb), (Verdict::MemoryLimit, Some(357.0 * 1024.0)));
        let reason = "global and static data need about 357 MB, more than the 64 MB limit (large global arrays)";
        assert_eq!(outcome.reason, reason);
    }

    #[test]
    fn an_outcome_has_the_start_of_the_output_and_the_end_of_the_errors() {
        let long = run(3, &"o".repeat(65 * 1024), &format!("{}é😀", "e".repeat(16 * 1024)));
        let outcome = judge_run(&RULES, long, None).unwrap();
        assert_eq!(
            (outcome.verdict, outcome.time_ms, outcome.memory_kb),
            (Verdict::RuntimeError, Some(10.0), Some(0.0))
        );
        assert_eq!((outcome.stdout.unwrap().len(), outcome.stdout_truncated), (64 * 1024, Some(true)));
        let stderr = outcome.stderr.unwrap();
        assert_eq!((units(&stderr), outcome.stderr_truncated), (16 * 1024 + 1, Some(true)));
        assert!(stderr.starts_with("…e") && stderr.ends_with("eé😀"));
        let mut cut = run(1, "\u{FEFF}12", "");
        cut.ran.stdout_bytes = 99;
        let outcome = judge_run(&RULES, cut, None).unwrap();
        assert_eq!((outcome.stdout.as_deref(), outcome.stdout_truncated), (Some("12"), Some(true)));
        assert_eq!(judge_run(&RULES, run(0, "", ""), None), None);
    }
}
