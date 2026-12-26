use common::files::SOURCE;
use common::number::show;
use common::text::{is_space, without_colors};
use explorer::{Answer, CORE_SLOWDOWN, HOST, KILLED, MEMORY_CUT, OUTPUT_CUT, Reply, signal};
use serde::{Deserialize, Serialize};

use crate::compare::{Checker, compare};
use crate::diff::window;
use crate::outcome::{Outcome, Run};
use crate::verdict::{Judged, Verdict, by_helper};

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Case {
    pub time_limit_ms: f64,
    pub checker: Checker,
    pub eps: f64,
    pub expected: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum Opinion {
    Outcome(Box<Outcome>),
    ToCheck(String),
}

fn not_run(answer: &Answer) -> Outcome {
    let build = answer.build.as_deref().unwrap_or(answer);
    if build.timed_out {
        let reason = format!("{HOST} stopped the compiler because it took too long");
        return Judged::new(Verdict::JudgeError, reason).into();
    }
    let said = without_colors(&(build.stdout.clone() + &build.stderr));
    let reason = said.split('\n').find(|line| line.contains("error")).unwrap_or_default();
    Outcome { stderr: Some(said.clone()), ..Judged::new(Verdict::CompilationError, reason).into() }
}

fn failure(answer: &Answer, took: f64, limit: f64) -> Option<Judged> {
    let fail = |verdict, reason: String| Some(Judged::new(verdict, reason));
    if answer.truncated {
        return fail(Verdict::JudgeError, OUTPUT_CUT.into());
    }
    if answer.timed_out {
        return fail(Verdict::TimeLimit, format!("{HOST} stopped the program because it took too long"));
    }
    if answer.code == KILLED {
        return fail(Verdict::JudgeError, MEMORY_CUT.into());
    }
    if answer.code != 0 {
        let reason = signal(answer.code).map_or_else(|| format!("exit code {}", answer.code), String::from);
        return fail(Verdict::RuntimeError, reason);
    }
    if took > f64::from(CORE_SLOWDOWN) * limit {
        let (took, limit) = (show(took), show(limit));
        let reason = format!("took {took} ms there, over {CORE_SLOWDOWN} times the time limit of {limit} ms");
        return fail(Verdict::TimeLimit, reason);
    }
    None
}

fn slowness(took: f64, limit: f64) -> Option<String> {
    let (shown, most) = (show(took), show(limit));
    (took > limit).then(|| {
        format!("took {shown} ms there, over the time limit of {most} ms; programs get half a processor core there, so it may still be fast enough")
    })
}

fn compared(case: &Case, stdout: &str, slow: Option<String>) -> Outcome {
    let Some(expected) = case.expected.as_deref().filter(|text| !text.chars().all(is_space)) else {
        return Judged::unchecked(slow).into();
    };
    let compared = compare(case.checker, case.eps, expected, stdout);
    let diff = (!compared.ok).then(|| window(expected, stdout, compared.expected_line, compared.actual_line));
    let judged = if compared.ok { Judged::accepted(slow) } else { Judged::new(Verdict::WrongAnswer, "") };
    Outcome { diff, ..judged.saying(Some(compared.message)).into() }
}

pub fn judge_answer(case: &Case, reply: &Reply, checker: Option<&Run>) -> Opinion {
    let answer = match reply.read(SOURCE) {
        Ok(answer) if answer.ran => answer,
        Ok(answer) => return Opinion::Outcome(Box::new(not_run(&answer))),
        Err(reason) => return Opinion::Outcome(Box::new(Judged::new(Verdict::JudgeError, reason).into())),
    };
    let (took, limit) = (f64::from(answer.ms.unwrap_or(0)), case.time_limit_ms);
    let outcome = match (failure(&answer, took, limit), checker) {
        (Some(judged), _) => judged.into(),
        (None, None) if case.checker == Checker::Custom => return Opinion::ToCheck(answer.stdout),
        (None, Some(checker)) => by_helper("checker", &checker.of_a_helper(case.checker), slowness(took, limit)).into(),
        (None, None) => compared(case, &answer.stdout, slowness(took, limit)),
    };
    let outcome = Outcome { time_ms: answer.ms.map(f64::from), ..outcome };
    Opinion::Outcome(Box::new(outcome.printing(&answer.stdout, answer.stdout.len(), &answer.stderr)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verdict::Ran;
    use crate::verdict::tests::ran;
    use serde_json::{Value, json};

    fn case(checker: Checker, expected: Option<&str>) -> Case {
        Case { time_limit_ms: 1000.0, checker, eps: 1e-6, expected: expected.map(String::from) }
    }

    fn answer(stdout: &str) -> Value {
        json!({ "code": 0, "didExecute": true, "execTime": 15, "stdout": [{ "text": stdout }] })
    }

    fn with(mut answer: Value, field: &str, value: Value) -> Value {
        answer[field] = value;
        answer
    }

    fn judged(case: &Case, answer: &Value, checker: Option<&Run>) -> Outcome {
        match judge_answer(case, &Reply::Answered(answer.to_string()), checker) {
            Opinion::Outcome(outcome) => *outcome,
            Opinion::ToCheck(_) => panic!("the checker was asked"),
        }
    }

    #[test]
    fn right_and_wrong_answers_are_compared_here() {
        let tokens = case(Checker::Tokens, Some("5"));
        let right = judged(&tokens, &answer("5"), None);
        assert_eq!((right.verdict, right.reason.as_str(), right.time_ms), (Verdict::Accepted, "", Some(15.0)));
        let wrong = judged(&tokens, &answer("6"), None);
        assert_eq!((wrong.verdict, wrong.diff.unwrap().rows.len()), (Verdict::WrongAnswer, 1));
        assert_eq!((wrong.stdout.as_deref(), wrong.stdout_bytes), (Some("6\n"), Some(2)));
        assert_eq!(judged(&case(Checker::Tokens, Some(" \n")), &answer("6"), None).verdict, Verdict::Unchecked);
        assert_eq!(judged(&tokens, &with(answer("5"), "execTime", Value::Null), None).time_ms, None);
    }

    #[test]
    fn the_time_counts_double_because_a_program_gets_half_a_core() {
        let tokens = case(Checker::Tokens, Some("5"));
        let took = |ms: u32| judged(&tokens, &with(answer("5"), "execTime", ms.into()), None);
        assert_eq!(took(1000).verdict, Verdict::Accepted);
        let slow = took(1001);
        assert_eq!(slow.verdict, Verdict::Slow);
        assert!(slow.reason.starts_with("took 1001 ms there, over the time limit of 1000 ms; programs get half"));
        assert_eq!(took(2000).verdict, Verdict::Slow);
        let over = took(2001);
        assert_eq!(over.verdict, Verdict::TimeLimit);
        assert_eq!(over.reason, "took 2001 ms there, over 2 times the time limit of 1000 ms");
    }

    #[test]
    fn what_compiler_explorer_cuts_short_gets_no_verdict_about_the_program() {
        let tokens = case(Checker::Tokens, Some("5"));
        let end = |field: &str, value: Value| {
            let outcome = judged(&tokens, &with(answer("5"), field, value), None);
            (outcome.verdict, outcome.reason)
        };
        assert_eq!(end("truncated", true.into()), (Verdict::JudgeError, OUTPUT_CUT.into()));
        assert_eq!(end("code", KILLED.into()), (Verdict::JudgeError, MEMORY_CUT.into()));
        assert_eq!(end("timedOut", true.into()).0, Verdict::TimeLimit);
        assert_eq!(end("code", 139.into()), (Verdict::RuntimeError, "Segmentation fault".into()));
        assert_eq!(end("code", 3.into()), (Verdict::RuntimeError, "exit code 3".into()));
    }

    #[test]
    fn code_that_did_not_compile_shows_the_first_error_without_colours() {
        let said = json!([{ "text": "warning: w" }, { "text": "\u{1b}[31m<source>:1: error: e\u{1b}[m" }]);
        let build = json!({ "code": 1, "stderr": said });
        let outcome = judged(&case(Checker::Tokens, None), &json!({ "code": -1, "buildResult": build }), None);
        assert_eq!((outcome.verdict, outcome.reason.as_str()), (Verdict::CompilationError, "main.cpp:1: error: e"));
        assert_eq!(outcome.stderr.as_deref(), Some("warning: w\nmain.cpp:1: error: e\n"));
        let slow = json!({ "code": -1, "buildResult": with(build, "timedOut", true.into()) });
        assert_eq!(judged(&case(Checker::Tokens, None), &slow, None).verdict, Verdict::JudgeError);
    }

    #[test]
    fn a_checker_is_asked_only_about_a_program_that_worked_and_then_decides() {
        let custom = case(Checker::Custom, None);
        let asked = judge_answer(&custom, &Reply::Answered(answer("7").to_string()), None);
        assert_eq!(asked, Opinion::ToCheck("7\n".into()));
        assert_eq!(judged(&custom, &with(answer("7"), "code", 1.into()), None).verdict, Verdict::RuntimeError);
        let checker = |exit| Run { ran: Ran { exit, ..ran() }, stdout: Vec::new(), stderr: b"no".into() };
        let slow = with(answer("7"), "execTime", 1500.into());
        assert_eq!(judged(&custom, &slow, Some(&checker(0))).verdict, Verdict::Slow);
        let wrong = judged(&custom, &answer("7"), Some(&checker(1)));
        assert_eq!((wrong.verdict, wrong.check_message.as_deref()), (Verdict::WrongAnswer, Some("no")));
        assert_eq!((wrong.stdout.as_deref(), wrong.time_ms), (Some("7\n"), Some(15.0)));
    }

    #[test]
    fn no_answer_is_no_verdict() {
        let Opinion::Outcome(outcome) = judge_answer(&case(Checker::Exact, None), &Reply::Unreachable, None) else {
            panic!()
        };
        assert_eq!(outcome.verdict, Verdict::JudgeError);
        assert!(outcome.reason.contains("check your connection"));
    }
}
