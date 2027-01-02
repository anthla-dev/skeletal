use common::limits::{LIMITS, judged_time_ms, program_memory_kb, stack_mb};
use common::number::{show, show_one_decimal};
use common::text::{bytes, first_units, is_space, trim};

use crate::verdict::{End, Judged, Rules, Run, Trap, TrapKind, Verdict};

const MOST_OF_THE_MEMORY: f64 = 0.95;
const SHOWN: usize = 200;

enum Ending<'a> {
    Because(&'a str),
    Threw { kind: &'a str, what: Option<&'a str> },
}

fn uncaught(stderr: &str) -> Option<Ending<'_>> {
    const TERMINATED: &str = "terminate called";
    stderr.match_indices(TERMINATED).find_map(|(at, _)| {
        let (line, next) = stderr
            .get(at + TERMINATED.len()..)?
            .split_once('\n')
            .unwrap_or_else(|| (stderr.get(at + TERMINATED.len()..).unwrap_or(""), ""));
        if let Some(why) = line.strip_prefix(": ").filter(|why| !why.is_empty()) {
            return Some(Ending::Because(why));
        }
        let (kind, _) = line.strip_prefix(" after throwing an instance of '")?.rsplit_once('\'')?;
        let what = next.strip_prefix(' ').and_then(|next| next.trim_start_matches(' ').strip_prefix("what(): "));
        let what = what.map(|what| what.trim_start_matches(' ').lines().next().unwrap_or(""));
        let what = what.filter(|what| what.starts_with(|c| !is_space(c)));
        (!kind.is_empty()).then_some(Ending::Threw { kind, what })
    })
}

pub(crate) fn failure(run: &Run, rules: &Rules) -> Option<Judged> {
    let fail = |verdict, reason: String| Some(Judged::new(verdict, reason));
    let limit = judged_time_ms(rules.time_limit_ms);
    let basis = || format!("({} ms × {} for WebAssembly)", show(rules.time_limit_ms), LIMITS.time_allowance);
    let memory_kb = program_memory_kb(run.memory_bytes, rules.memory_limit_mb);
    let memory_limit_kb = rules.memory_limit_mb * 1024.0;
    let used = || show_one_decimal(memory_kb / 1024.0);
    let most = || show(rules.memory_limit_mb);
    let trap = run.end.trap();
    let took = show(run.wall_ms);

    if let End::Failed(why) = &run.end {
        return fail(Verdict::JudgeError, why.clone());
    }
    if run.end == End::TimedOut {
        let reason = format!("stopped after {took} ms; the limit is {} ms {}", show(limit), basis());
        return fail(Verdict::TimeLimit, reason);
    }
    if run.wall_ms > limit {
        return fail(Verdict::TimeLimit, format!("wall time {took} ms exceeds {} ms {}", show(limit), basis()));
    }
    if trap == Some(TrapKind::OutputLimit) {
        return fail(Verdict::OutputLimit, format!("output exceeded {}", bytes(LIMITS.output_bytes.into())));
    }
    if memory_kb > memory_limit_kb {
        return fail(Verdict::MemoryLimit, format!("memory {} MB exceeds {} MB", used(), most()));
    }
    let said = run.said();
    if run.end != End::Exited(0) && said.contains("bad_alloc") {
        return fail(Verdict::MemoryLimit, "bad_alloc (allocation failed at the memory limit)".into());
    }
    if trap == Some(TrapKind::Abort) && memory_kb >= MOST_OF_THE_MEMORY * memory_limit_kb {
        let near =
            format!("aborted at {} MB, within 5% of the {} MB limit (likely an allocation failure)", used(), most());
        return fail(Verdict::MemoryLimit, near);
    }
    match &run.end {
        End::Trapped(trap) => fail(Verdict::RuntimeError, crash(trap, &said, rules)),
        &End::Exited(code) if code != 0 => fail(Verdict::RuntimeError, exit_code(code, &said)),
        _ => None,
    }
}

fn exit_code(code: i32, said: &str) -> String {
    let last = said.lines().rev().map(trim).find(|line| !line.is_empty());
    let last = last.map_or_else(String::new, |last| format!(": {}", first_units(last, SHOWN)));
    format!("exit code {code}{last}")
}

fn crash(trap: &Trap, stderr: &str, rules: &Rules) -> String {
    let (signal, hint) = match trap.kind {
        TrapKind::StackOverflow => {
            return format!(
                "stack overflow: the program needed more than its {} MB stack; move large arrays out of recursive functions or make them global",
                show(stack_mb(rules.memory_limit_mb))
            );
        }
        TrapKind::TooDeep => {
            return "stack overflow: the recursion went as deep as Run can follow, over a million simple calls; it may never end".into();
        }
        TrapKind::BrowserStack => {
            return "browser stack limit: the recursion is too deep for this browser; recent versions of Chrome, Edge, Firefox and Safari go over a million calls deep".into();
        }
        TrapKind::Other | TrapKind::OutputLimit => return trap.message.clone(),
        TrapKind::Memory => ("SIGSEGV", "out-of-bounds memory access, null pointer, or overflowing a fixed-size array"),
        TrapKind::Arithmetic => ("SIGFPE", "arithmetic error, e.g. integer division by zero"),
        TrapKind::Abort => ("SIGABRT", "aborted: failed assert, abort(), or a library check"),
    };
    match uncaught(stderr) {
        Some(Ending::Because(why)) => why.into(),
        Some(Ending::Threw { kind, what }) => {
            let what = what.map_or_else(String::new, |what| format!(": {}", first_units(what, SHOWN)));
            format!("uncaught exception of type {kind}{what}")
        }
        None => format!("trapped with {signal} ({hint})"),
    }
}
