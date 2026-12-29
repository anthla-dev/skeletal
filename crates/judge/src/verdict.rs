use common::number::show;
use common::text::{first_units, trim, without_colors};
use serde::{Deserialize, Serialize};

use crate::compare::{Checker, Comparison};
use crate::failure::failure;

pub(crate) const CANCELLED: &str = "cancelled";
const SHOWN_OF_A_HELPER: usize = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum Verdict {
    #[serde(rename = "AC")]
    Accepted,
    #[serde(rename = "SLOW")]
    Slow,
    #[serde(rename = "WA")]
    WrongAnswer,
    #[serde(rename = "TLE")]
    TimeLimit,
    #[serde(rename = "ILE")]
    IdlenessLimit,
    #[serde(rename = "MLE")]
    MemoryLimit,
    #[serde(rename = "OLE")]
    OutputLimit,
    #[serde(rename = "RE")]
    RuntimeError,
    #[serde(rename = "CE")]
    CompilationError,
    #[serde(rename = "RAN")]
    Unchecked,
    #[serde(rename = "IE")]
    JudgeError,
    #[serde(rename = "SKIP")]
    Skipped,
}

impl Verdict {
    pub const ALL: [Self; 12] = [
        Self::Accepted,
        Self::Slow,
        Self::WrongAnswer,
        Self::TimeLimit,
        Self::IdlenessLimit,
        Self::MemoryLimit,
        Self::OutputLimit,
        Self::RuntimeError,
        Self::CompilationError,
        Self::Unchecked,
        Self::JudgeError,
        Self::Skipped,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Accepted => "Accepted",
            Self::Slow => "Accepted, but slow",
            Self::WrongAnswer => "Wrong answer",
            Self::TimeLimit => "Time limit exceeded",
            Self::IdlenessLimit => "Idleness limit exceeded",
            Self::MemoryLimit => "Memory limit exceeded",
            Self::OutputLimit => "Output limit exceeded",
            Self::RuntimeError => "Runtime error",
            Self::CompilationError => "Compilation error",
            Self::Unchecked => "Ran without a check",
            Self::JudgeError => "Judge error",
            Self::Skipped => "Stopped",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum TrapKind {
    #[serde(rename = "OLE")]
    OutputLimit,
    #[serde(rename = "STACK_OVERFLOW")]
    StackOverflow,
    #[serde(rename = "STACK")]
    BrowserStack,
    #[serde(rename = "TOO_DEEP")]
    TooDeep,
    #[serde(rename = "SIGSEGV")]
    Memory,
    #[serde(rename = "SIGFPE")]
    Arithmetic,
    #[serde(rename = "SIGABRT")]
    Abort,
    #[serde(rename = "ERROR")]
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct Trap {
    pub kind: TrapKind,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Rules {
    pub time_limit_ms: f64,
    pub memory_limit_mb: f64,
    pub checker: Checker,
    pub has_expected: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Ran {
    pub exit: i32,
    pub trap: Option<Trap>,
    pub wall_ms: f64,
    pub memory_bytes: f64,
    pub timed_out: bool,
    pub stuck: bool,
    pub ended_at: f64,
    pub error: Option<String>,
    pub check: Option<Comparison>,
    pub stdout_bytes: usize,
    #[serde(skip)]
    pub(crate) said: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Judged {
    pub verdict: Verdict,
    pub reason: String,
    pub check_message: Option<String>,
}

impl Judged {
    pub(crate) fn new(verdict: Verdict, reason: impl Into<String>) -> Self {
        Self { verdict, reason: reason.into(), check_message: None }
    }

    pub(crate) fn saying(self, message: Option<String>) -> Self {
        Self { check_message: message, ..self }
    }

    pub(crate) fn accepted(slow: Option<String>) -> Self {
        slow.map_or_else(|| Self::new(Verdict::Accepted, ""), |slow| Self::new(Verdict::Slow, slow))
    }

    pub(crate) fn unchecked(slow: Option<String>) -> Self {
        let slow = slow.map_or_else(String::new, |slow| format!("; {slow}"));
        Self::new(Verdict::Unchecked, format!("no expected output to compare against{slow}"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Decision {
    Accepted,
    Rejected,
    Partial,
    Failed,
}

fn decision(exit: i32) -> Decision {
    match exit {
        0 => Decision::Accepted,
        1 | 2 | 4 | 8 => Decision::Rejected,
        7 | 50..=250 => Decision::Partial,
        _ => Decision::Failed,
    }
}

fn slowness(wall_ms: f64, rules: &Rules) -> Option<String> {
    let advice = if rules.checker == Checker::Interactive { "" } else { ", so press Check with GCC to find out" };
    (wall_ms > rules.time_limit_ms).then(|| {
        format!(
            "took {} ms, over the time limit of {} ms; native code is usually faster{advice}",
            show(wall_ms),
            show(rules.time_limit_ms)
        )
    })
}

pub(crate) fn by_helper(name: &str, helper: &Ran, slow: Option<String>) -> Judged {
    let plain = without_colors(&helper.said);
    let message = Some(first_units(trim(&plain), SHOWN_OF_A_HELPER)).filter(|said| !said.is_empty()).map(String::from);
    let code = helper.exit;
    let judged = match (&helper.error, &helper.trap) {
        (Some(error), _) if error == CANCELLED => return Judged::new(Verdict::Skipped, CANCELLED),
        (Some(error), _) => Judged::new(Verdict::JudgeError, format!("the {name} failed: {error}")),
        (None, _) if helper.timed_out => {
            Judged::new(Verdict::JudgeError, format!("the {name} ran past the time limit"))
        }
        (None, Some(trap)) => Judged::new(Verdict::JudgeError, format!("the {name} crashed: {}", trap.message)),
        (None, None) => match decision(code) {
            Decision::Accepted => Judged::accepted(slow),
            Decision::Rejected => {
                Judged::new(Verdict::WrongAnswer, format!("the {name} rejected the answer (exit code {code})"))
            }
            Decision::Partial => Judged::new(
                Verdict::WrongAnswer,
                format!("the {name} gave the answer only a part of the points (exit code {code})"),
            ),
            Decision::Failed => Judged::new(Verdict::JudgeError, format!("the {name} exited with code {code}")),
        },
    };
    judged.saying(message)
}

pub(crate) fn decide(rules: &Rules, program: &Ran, helper: Option<&Ran>) -> Option<Judged> {
    let failed = failure(program, rules);
    let slow = slowness(program.wall_ms, rules);
    match (rules.checker, helper) {
        (Checker::Interactive, Some(interactor)) => {
            if program.stuck || interactor.stuck {
                let reason = "your program and the interactor were both waiting for the other; flush after each line you print (endl or fflush(stdout))";
                return Some(Judged::new(Verdict::IdlenessLimit, reason));
            }
            let judged = by_helper("interactor", interactor, slow);
            let came_first = judged.verdict == Verdict::WrongAnswer && interactor.ended_at <= program.ended_at;
            Some(failed.filter(|_| !came_first).unwrap_or(judged))
        }
        (Checker::Custom, Some(checker)) => Some(failed.unwrap_or_else(|| by_helper("checker", checker, slow))),
        (Checker::Custom, None) => failed,
        _ => Some(failed.unwrap_or_else(|| match &program.check {
            _ if !rules.has_expected => Judged::unchecked(slow),
            None => Judged::new(Verdict::JudgeError, "the output was not compared"),
            Some(check) if check.ok => Judged::accepted(slow).saying(Some(check.message.clone())),
            Some(check) => Judged::new(Verdict::WrongAnswer, "").saying(Some(check.message.clone())),
        })),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use common::limits::{MB, stack_mb};

    pub(crate) const RULES: Rules =
        Rules { time_limit_ms: 1000.0, memory_limit_mb: 256.0, checker: Checker::Custom, has_expected: true };

    pub(crate) fn ran() -> Ran {
        Ran {
            exit: 0,
            trap: None,
            wall_ms: 10.0,
            memory_bytes: 0.0,
            timed_out: false,
            stuck: false,
            ended_at: 0.0,
            error: None,
            check: None,
            stdout_bytes: 0,
            said: String::new(),
        }
    }

    #[expect(clippy::unnecessary_wraps, reason = "it stands for how a program ended")]
    fn trap(kind: TrapKind) -> Option<Trap> {
        Some(Trap { kind, message: "unreachable executed".into() })
    }

    fn uses(rules: &Rules, memory_mb: f64) -> f64 {
        (memory_mb + stack_mb(rules.memory_limit_mb)) * f64::from(MB)
    }

    fn failed(ran: &Ran, rules: &Rules) -> Option<(Verdict, String)> {
        decide(rules, ran, None).map(|judged| (judged.verdict, judged.reason))
    }

    fn reason(ran: &Ran) -> String {
        failed(ran, &RULES).unwrap().1
    }

    #[test]
    fn a_clean_run_is_left_to_the_checker() {
        assert_eq!(failed(&ran(), &RULES), None);
        let busy =
            Ran { wall_ms: 2000.0, memory_bytes: uses(&RULES, 256.0), said: "warning: something\n".into(), ..ran() };
        assert_eq!(failed(&busy, &RULES), None);
    }

    #[test]
    fn a_cancelled_run_is_skipped_and_any_other_failure_to_run_is_the_judge_s_fault() {
        let ended = |error: &str| Ran { error: Some(error.into()), timed_out: true, ..ran() };
        assert_eq!(failed(&ended("cancelled"), &RULES), Some((Verdict::Skipped, "cancelled".into())));
        let slow_start = "the program did not start within 30 s";
        assert_eq!(failed(&ended(slow_start), &RULES), Some((Verdict::JudgeError, slow_start.into())));
    }

    #[test]
    fn the_time_limit_is_three_times_the_problem_s_and_only_past_it() {
        let took = |wall_ms, timed_out| Ran { wall_ms, timed_out, ..ran() };
        assert_eq!(
            reason(&took(3600.0, true)),
            "stopped after 3600 ms; the limit is 3000 ms (1000 ms × 3 for WebAssembly)"
        );
        assert_eq!(reason(&took(3001.0, false)), "wall time 3001 ms exceeds 3000 ms (1000 ms × 3 for WebAssembly)");
        assert_eq!(failed(&took(3000.0, false), &RULES), None);
        let short = Rules { time_limit_ms: 150.0, ..RULES };
        assert_eq!(failed(&took(451.0, false), &short).unwrap().0, Verdict::TimeLimit);
    }

    #[test]
    fn a_run_is_slow_once_it_is_over_the_time_limit_itself() {
        let checked = Comparison { ok: true, message: "1 token match".into(), expected_line: None, actual_line: None };
        let judge = |wall_ms, checker| {
            let rules = Rules { checker, ..RULES };
            decide(&rules, &Ran { wall_ms, check: Some(checked.clone()), ..ran() }, Some(&ran())).unwrap()
        };
        assert_eq!(judge(1000.0, Checker::Tokens).verdict, Verdict::Accepted);
        let slow = judge(1001.0, Checker::Tokens);
        assert_eq!((slow.verdict, slow.check_message.as_deref()), (Verdict::Slow, Some("1 token match")));
        assert_eq!(
            slow.reason,
            "took 1001 ms, over the time limit of 1000 ms; native code is usually faster, so press Check with GCC to find out"
        );
        let talked = judge(1001.0, Checker::Interactive);
        assert_eq!(talked.reason, "took 1001 ms, over the time limit of 1000 ms; native code is usually faster");
    }

    #[test]
    fn too_much_output_or_memory_is_named_with_the_limit() {
        let loud = Ran { trap: trap(TrapKind::OutputLimit), exit: 1, ..ran() };
        assert_eq!(failed(&loud, &RULES), Some((Verdict::OutputLimit, "output exceeded 64 MB".into())));
        let small = Rules { memory_limit_mb: 64.0, ..RULES };
        let used = |more: f64| Ran { memory_bytes: uses(&small, 64.0) + more, ..ran() };
        assert_eq!(failed(&used(1024.0), &small), Some((Verdict::MemoryLimit, "memory 64.0 MB exceeds 64 MB".into())));
        assert_eq!(failed(&used(0.0), &small), None);
    }

    #[test]
    fn a_crash_from_a_failed_allocation_is_a_memory_limit_but_not_a_clean_exit_that_printed_the_words() {
        let said = "terminate called after throwing an instance of 'std::bad_alloc'\n  what():  std::bad_alloc\n";
        let aborted = Ran { said: said.into(), trap: trap(TrapKind::Abort), ..ran() };
        let bad_alloc = "bad_alloc (allocation failed at the memory limit)";
        assert_eq!(failed(&aborted, &RULES), Some((Verdict::MemoryLimit, bad_alloc.into())));
        assert_eq!(failed(&Ran { exit: 1, trap: None, ..aborted.clone() }, &RULES).unwrap().0, Verdict::MemoryLimit);
        assert_eq!(failed(&Ran { trap: None, ..aborted }, &RULES), None);
    }

    #[test]
    fn an_exception_that_nothing_caught_is_named() {
        let ended = |said: &str| reason(&Ran { trap: trap(TrapKind::Abort), said: said.into(), ..ran() });
        let threw = "terminate called after throwing an instance of";
        for (said, expected) in [
            (
                format!("debugging\n{threw} 'std::out_of_range'\n  what():  vector\n"),
                "uncaught exception of type std::out_of_range: vector",
            ),
            (format!("{threw} 'int'\n"), "uncaught exception of type int"),
            (format!("{threw} 'int'"), "uncaught exception of type int"),
            (format!("{threw} 'std::runtime_error'\n  what():  \n"), "uncaught exception of type std::runtime_error"),
            (format!("{threw} 'A<'x'>'\n  what():  a\nb\n"), "uncaught exception of type A<'x'>: a"),
            (
                "terminate called: an exception tried to leave a noexcept function or a destructor\n".into(),
                "an exception tried to leave a noexcept function or a destructor",
            ),
            (
                "terminate called without an active exception\n".into(),
                "trapped with SIGABRT (aborted: failed assert, abort(), or a library check)",
            ),
        ] {
            assert_eq!(ended(&said), expected);
        }
        let long = format!("{threw} 'E'\n  what():  {}\n", "x".repeat(300));
        assert_eq!(ended(&long), format!("uncaught exception of type E: {}", "x".repeat(200)));
    }

    #[test]
    fn an_abort_within_5_percent_of_the_memory_limit_is_a_memory_limit() {
        let rules = Rules { memory_limit_mb: 100.0, ..RULES };
        let at =
            |memory_mb, kind| failed(&Ran { trap: trap(kind), memory_bytes: uses(&rules, memory_mb), ..ran() }, &rules);
        let near = "aborted at 95.0 MB, within 5% of the 100 MB limit (likely an allocation failure)";
        assert_eq!(at(95.0, TrapKind::Abort), Some((Verdict::MemoryLimit, near.into())));
        assert_eq!(at(94.0, TrapKind::Abort).unwrap().0, Verdict::RuntimeError);
        assert_eq!(at(99.0, TrapKind::Memory).unwrap().0, Verdict::RuntimeError);
    }

    #[test]
    fn each_crash_is_explained() {
        let ended = |kind| reason(&Ran { trap: trap(kind), ..ran() });
        assert_eq!(
            ended(TrapKind::StackOverflow),
            "stack overflow: the program needed more than its 256 MB stack; move large arrays out of recursive functions or make them global"
        );
        let small = Rules { memory_limit_mb: 64.0, ..RULES };
        let overflow = Ran { trap: trap(TrapKind::StackOverflow), ..ran() };
        assert!(failed(&overflow, &small).unwrap().1.contains("its 64 MB stack"));
        assert!(ended(TrapKind::BrowserStack).starts_with("browser stack limit"));
        assert!(ended(TrapKind::TooDeep).ends_with("it may never end"));
        assert_eq!(
            ended(TrapKind::Memory),
            "trapped with SIGSEGV (out-of-bounds memory access, null pointer, or overflowing a fixed-size array)"
        );
        assert_eq!(
            ended(TrapKind::Arithmetic),
            "trapped with SIGFPE (arithmetic error, e.g. integer division by zero)"
        );
        assert_eq!(ended(TrapKind::Other), "unreachable executed");
    }

    #[test]
    fn an_exit_code_comes_with_the_last_line_of_standard_error() {
        let ended = |exit, said: &str| reason(&Ran { exit, said: said.into(), ..ran() });
        assert_eq!(ended(3, ""), "exit code 3");
        assert_eq!(ended(1, "first\n  Assertion `n > 0` failed.  \n\n"), "exit code 1: Assertion `n > 0` failed.");
        assert_eq!(ended(1, &"x".repeat(300)), format!("exit code 1: {}", "x".repeat(200)));
    }

    #[test]
    fn the_order_is_fixed_cancelled_judge_error_time_output_memory_and_then_crashes() {
        let everything = Ran {
            timed_out: true,
            wall_ms: 5000.0,
            trap: trap(TrapKind::OutputLimit),
            memory_bytes: 1e10,
            exit: 1,
            error: Some("cancelled".into()),
            ..ran()
        };
        let verdict = |ran: &Ran| failed(ran, &RULES).unwrap().0;
        assert_eq!(verdict(&everything), Verdict::Skipped);
        let everything = Ran { error: Some("worker crashed".into()), ..everything };
        assert_eq!(verdict(&everything), Verdict::JudgeError);
        let everything = Ran { error: None, ..everything };
        assert_eq!(verdict(&everything), Verdict::TimeLimit);
        let everything = Ran { timed_out: false, wall_ms: 10.0, ..everything };
        assert_eq!(verdict(&everything), Verdict::OutputLimit);
        let everything = Ran { trap: trap(TrapKind::Memory), ..everything };
        assert_eq!(verdict(&everything), Verdict::MemoryLimit);
        assert!(reason(&Ran { memory_bytes: 0.0, ..everything }).contains("SIGSEGV"));
    }

    #[test]
    fn exit_codes_mean_what_testlib_means_by_them() {
        use Decision::{Accepted, Failed, Partial, Rejected};
        assert_eq!([0, 1, 2, 4, 8].map(decision), [Accepted, Rejected, Rejected, Rejected, Rejected]);
        assert_eq!([7, 50, 66, 250].map(decision), [Partial; 4]);
        assert_eq!([3, 5, 251, 255, -1].map(decision), [Failed; 5]);
    }

    #[test]
    fn the_checker_is_blamed_not_the_program_when_it_hangs_crashes_or_cannot_run() {
        let judge = |helper: Ran| {
            let judged = decide(&RULES, &ran(), Some(&helper)).unwrap();
            (judged.verdict, judged.reason)
        };
        let error = |reason: &str| (Verdict::JudgeError, reason.to_string());
        assert_eq!(judge(Ran { timed_out: true, ..ran() }), error("the checker ran past the time limit"));
        assert_eq!(
            judge(Ran { trap: trap(TrapKind::Abort), ..ran() }),
            error("the checker crashed: unreachable executed")
        );
        assert_eq!(judge(Ran { error: Some("no worker".into()), ..ran() }), error("the checker failed: no worker"));
        assert_eq!(judge(Ran { exit: 3, ..ran() }), error("the checker exited with code 3"));
        assert_eq!(judge(Ran { error: Some("cancelled".into()), ..ran() }).0, Verdict::Skipped);
        let rejected = (Verdict::WrongAnswer, "the checker rejected the answer (exit code 1)".to_string());
        assert_eq!(judge(Ran { exit: 1, ..ran() }), rejected);
    }

    #[test]
    fn a_failed_program_is_never_shown_to_its_checker() {
        let crashed = Ran { exit: 1, ..ran() };
        assert_eq!(decide(&RULES, &crashed, None).unwrap().verdict, Verdict::RuntimeError);
        assert_eq!(decide(&RULES, &crashed, Some(&ran())).unwrap().verdict, Verdict::RuntimeError);
        assert_eq!(decide(&RULES, &ran(), None), None);
    }

    #[test]
    fn what_a_helper_said_is_shown_without_colours_and_not_all_of_a_flood() {
        let said =
            |text: &str| decide(&RULES, &ran(), Some(&Ran { said: text.into(), ..ran() })).unwrap().check_message;
        assert_eq!(said("\u{1b}[1;32mok \u{1b}[0m3 numbers\u{1b}[0m\n").as_deref(), Some("ok 3 numbers"));
        assert_eq!(said(" \n"), None);
        assert_eq!(said(&"x".repeat(5000)).unwrap().len(), 2000);
    }

    #[test]
    fn two_programs_that_wait_for_each_other_are_idle() {
        let rules = Rules { checker: Checker::Interactive, ..RULES };
        let judged = decide(&rules, &Ran { stuck: true, timed_out: true, ..ran() }, Some(&ran())).unwrap();
        assert_eq!(judged.verdict, Verdict::IdlenessLimit);
        assert!(judged.reason.contains("flush"));
    }

    #[test]
    fn an_interactor_that_rejects_first_wins_over_the_crash_that_follows() {
        let rules = Rules { checker: Checker::Interactive, ..RULES };
        let crashed = Ran { exit: 1, ended_at: 20.0, ..ran() };
        let judge = |exit, ended_at| decide(&rules, &crashed, Some(&Ran { exit, ended_at, ..ran() })).unwrap().verdict;
        assert_eq!(judge(1, 20.0), Verdict::WrongAnswer);
        assert_eq!(judge(1, 21.0), Verdict::RuntimeError);
        assert_eq!(judge(0, 10.0), Verdict::RuntimeError);
    }

    #[test]
    fn a_comparison_decides_when_there_is_something_to_compare_with() {
        let rules = Rules { checker: Checker::Tokens, ..RULES };
        let check = |ok| Some(Comparison { ok, message: "m".into(), expected_line: None, actual_line: None });
        let judge = |rules: &Rules, check| decide(rules, &Ran { check, ..ran() }, None).unwrap();
        assert_eq!(judge(&rules, check(true)), Judged::new(Verdict::Accepted, "").saying(Some("m".into())));
        assert_eq!(judge(&rules, check(false)), Judged::new(Verdict::WrongAnswer, "").saying(Some("m".into())));
        assert_eq!(judge(&rules, None).reason, "the output was not compared");
        let unchecked = judge(&Rules { has_expected: false, time_limit_ms: 5.0, ..rules }, None);
        assert_eq!(unchecked.verdict, Verdict::Unchecked);
        assert!(unchecked.reason.starts_with("no expected output to compare against; took 10 ms"));
    }
}
