use std::collections::HashSet;

use common::limits;
use explorer::{Code, Reply};
use judge::{Case, Ran, Rules, Run, judge_answer, judge_run, judge_too_big};
use rewrite::{deepen, protect, sample};
use source::{enclosing, facts, read_log};
use statement::{read, read_link};

use crate::door::{NONE, json, letters, reply, reply_json, texts};

const UNREACHABLE: u16 = 0;

#[unsafe(export_name = "protect")]
extern "C" fn protect_module() -> i32 {
    let [module] = letters();
    protect(&module).map_or(NONE, reply)
}

#[unsafe(export_name = "deepen")]
extern "C" fn deepen_module(stack_bytes: u32) -> i32 {
    let [module] = letters();
    deepen(&module, stack_bytes).ok().flatten().map_or(NONE, reply)
}

#[unsafe(export_name = "sample")]
extern "C" fn sample_module() -> i32 {
    let [linked] = letters();
    sample(&linked).map_or(NONE, |sampled| reply(protect(&sampled).unwrap_or(sampled)))
}

#[unsafe(export_name = "locateCrash")]
extern "C" fn locate_crash(is_deep: bool) -> i32 {
    let [linked, stack, names] = letters();
    let names: HashSet<String> = json(&names);
    reply_json(&locate::crash(&linked, is_deep, &crate::door::text(stack), |name| names.contains(name)))
}

#[unsafe(export_name = "hotLines")]
extern "C" fn hot_lines(is_deep: bool) -> i32 {
    let [linked, moments, names] = letters();
    let names: HashSet<String> = json(&names);
    reply_json(&locate::hot(&linked, is_deep, &json::<Vec<locate::Moment>>(&moments), |name| names.contains(name)))
}

fn run() -> Run {
    let [ran, stdout, stderr] = letters();
    Run { ran: json::<Ran>(&ran), stdout, stderr }
}

#[unsafe(export_name = "judgeRun")]
extern "C" fn judge_run_json(has_helper: bool) -> i32 {
    let helper = has_helper.then(run);
    let program = run();
    let [rules] = letters();
    judge_run(&json::<Rules>(&rules), program, helper.as_ref()).map_or(NONE, |outcome| reply_json(&outcome))
}

#[unsafe(export_name = "judgeTooBig")]
extern "C" fn judge_too_big_json(memory_needed: u32, memory_limit_mb: f64) -> i32 {
    reply_json(&judge_too_big(memory_needed, memory_limit_mb))
}

pub(crate) fn reply_from(status: u16, text: String) -> Reply {
    match status {
        UNREACHABLE => Reply::Unreachable,
        200..=299 => Reply::Answered(text),
        _ => Reply::Refused { status, retry_after: Some(text) },
    }
}

#[unsafe(export_name = "judgeAnswer")]
extern "C" fn judge_answer_json(status: u16, has_checker: bool) -> i32 {
    let checker = has_checker.then(run);
    let [case, text] = letters();
    let answer = reply_from(status, crate::door::text(text));
    reply_json(&judge_answer(&json::<Case>(&case), &answer, checker.as_ref()))
}

#[unsafe(export_name = "judgeRequest")]
extern "C" fn judge_request() -> i32 {
    let [code, stdin] = letters();
    reply(json::<Code>(&code).judge_request(&crate::door::text(stdin)))
}

#[unsafe(export_name = "facts")]
extern "C" fn facts_json() -> i32 {
    let [source] = texts();
    reply_json(&facts(&source))
}

#[unsafe(export_name = "scopes")]
extern "C" fn scopes_json() -> i32 {
    let [before_the_cursor] = texts();
    reply_json(&enclosing(&before_the_cursor))
}

#[unsafe(export_name = "readLog")]
extern "C" fn read_log_json() -> i32 {
    let [log, names] = texts();
    let names: HashSet<String> = json(names.as_bytes());
    reply_json(&read_log(&log, |name| names.contains(name)))
}

#[unsafe(export_name = "readStatement")]
extern "C" fn read_statement_json() -> i32 {
    let [copied] = texts();
    read(&copied).map_or(NONE, |statement| reply_json(&statement))
}

#[unsafe(export_name = "readLink")]
extern "C" fn read_link_json() -> i32 {
    let [hash] = texts();
    read_link(&hash).map_or(NONE, |statement| reply_json(&statement))
}

#[unsafe(export_name = "stackMb")]
extern "C" fn stack_mb(memory_limit_mb: f64) -> f64 {
    limits::stack_mb(memory_limit_mb)
}

#[unsafe(export_name = "killAfterMs")]
extern "C" fn kill_after_ms(time_limit_ms: f64) -> f64 {
    limits::kill_after_ms(time_limit_ms)
}

#[unsafe(export_name = "maxMemoryBytes")]
extern "C" fn max_memory_bytes(memory_limit_mb: f64) -> f64 {
    limits::max_memory_bytes(memory_limit_mb)
}
