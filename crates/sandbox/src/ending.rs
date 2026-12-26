use judge::{Trap, TrapKind};
use serde::Deserialize;

use crate::Ending;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    Exit(i32),
    OutputLimit,
    TooDeep,
    Raised(u32),
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct Thrown {
    pub message: String,
    pub overflowed: bool,
    pub exception: bool,
}

const BROWSER_STACK: &[&str] = &["call stack", "too much recursion"];
const MEMORY: &[&str] = &["out of bounds", "memory access"];
const ARITHMETIC: &[&str] = &[
    "divide by zero",
    "division by zero",
    "divided by zero",
    "remainder by zero",
    "integer overflow",
    "unrepresentable",
];
const ABORT: &[&str] = &["unreachable"];

fn kind_of(thrown: &Thrown) -> TrapKind {
    if thrown.overflowed {
        return TrapKind::StackOverflow;
    }
    let message = thrown.message.to_lowercase();
    let says = |words: &[&str]| words.iter().any(|&word| message.contains(word));
    if says(BROWSER_STACK) {
        TrapKind::BrowserStack
    } else if says(MEMORY) {
        TrapKind::Memory
    } else if says(ARITHMETIC) {
        TrapKind::Arithmetic
    } else if says(ABORT) {
        TrapKind::Abort
    } else {
        TrapKind::Other
    }
}

pub(crate) fn describe(stopped: Option<Stop>, thrown: Option<&Thrown>) -> Ending {
    let trapped = |kind, message: &str| Ending { exit: 0, trap: Some(Trap { kind, message: message.into() }) };
    match (stopped, thrown) {
        (Some(Stop::Exit(exit)), _) => Ending { exit, trap: None },
        (Some(Stop::OutputLimit), _) => trapped(TrapKind::OutputLimit, "it printed too much"),
        (Some(Stop::TooDeep), _) => trapped(TrapKind::TooDeep, "the recursion filled every stack"),
        (Some(Stop::Raised(signal)), _) => trapped(TrapKind::Other, &format!("raised signal {signal}")),
        (None, None) => Ending { exit: 0, trap: None },
        (None, Some(thrown)) => match kind_of(thrown) {
            TrapKind::Other if thrown.exception => trapped(TrapKind::Other, "uncaught exception, thrown outside main"),
            kind => trapped(kind, &thrown.message),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(message: &str) -> TrapKind {
        kind_of(&Thrown { message: message.into(), overflowed: false, exception: false })
    }

    #[test]
    fn each_crash_is_recognised_in_the_words_of_chrome_firefox_and_safari() {
        for (messages, expected) in [
            (
                ["Maximum call stack size exceeded", "too much recursion", "Maximum call stack size exceeded."],
                TrapKind::BrowserStack,
            ),
            (["memory access out of bounds", "index out of bounds", "Out of bounds memory access"], TrapKind::Memory),
            (["divide by zero", "integer divide by zero", "Division by zero"], TrapKind::Arithmetic),
            (["divide result unrepresentable", "integer overflow", "Integer overflow"], TrapKind::Arithmetic),
            (["unreachable", "unreachable executed", "Unreachable code should not be executed"], TrapKind::Abort),
            (["null function", "indirect call to null", "other"], TrapKind::Other),
        ] {
            assert_eq!(messages.map(kind), [expected; 3]);
        }
    }

    #[test]
    fn what_stopped_the_program_comes_before_the_error_that_ended_it() {
        let thrown = Thrown { message: "unreachable".into(), overflowed: false, exception: false };
        let end = |stop| describe(stop, Some(&thrown));
        assert_eq!(end(Some(Stop::Exit(3))), Ending { exit: 3, trap: None });
        assert_eq!(end(Some(Stop::OutputLimit)).trap.unwrap().kind, TrapKind::OutputLimit);
        assert_eq!(end(Some(Stop::TooDeep)).trap.unwrap().kind, TrapKind::TooDeep);
        assert_eq!(end(None).trap.unwrap(), Trap { kind: TrapKind::Abort, message: "unreachable".into() });
        assert_eq!(describe(None, None), Ending { exit: 0, trap: None });
        let overflowed = Thrown { overflowed: true, ..thrown };
        assert_eq!(describe(None, Some(&overflowed)).trap.unwrap().kind, TrapKind::StackOverflow);
        let exception = Thrown { message: "wasm exception".into(), overflowed: false, exception: true };
        let trap = describe(None, Some(&exception)).trap.unwrap();
        assert_eq!(trap.message, "uncaught exception, thrown outside main");
    }
}
