use judge::{Trap, TrapKind};
use serde::Deserialize;

use crate::Ending;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    Exit(i32),
    OutputLimit,
    Overflowed,
    TooDeep,
    Raised(u32),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Thrown {
    pub message: String,
    pub stack: String,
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

fn kind_of(message: &str) -> TrapKind {
    let message = message.to_lowercase();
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
        (Some(Stop::Overflowed), _) => trapped(TrapKind::StackOverflow, "it needed more than its stack"),
        (Some(Stop::TooDeep), _) => trapped(TrapKind::TooDeep, "the recursion filled every stack"),
        (Some(Stop::Raised(signal)), _) => trapped(TrapKind::Other, &format!("raised signal {signal}")),
        (None, None) => Ending { exit: 0, trap: None },
        (None, Some(thrown)) => match kind_of(&thrown.message) {
            TrapKind::Other if thrown.exception => trapped(TrapKind::Other, "uncaught exception, thrown outside main"),
            kind => trapped(kind, &thrown.message),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            assert_eq!(messages.map(kind_of), [expected; 3]);
        }
    }

    #[test]
    fn what_stopped_the_program_comes_before_the_error_that_ended_it() {
        let thrown = Thrown { message: "unreachable".into(), ..Thrown::default() };
        let end = |stop| describe(stop, Some(&thrown));
        assert_eq!(end(Some(Stop::Exit(3))), Ending { exit: 3, trap: None });
        let kinds = [Stop::OutputLimit, Stop::Overflowed, Stop::TooDeep].map(|stop| end(Some(stop)).trap.unwrap().kind);
        assert_eq!(kinds, [TrapKind::OutputLimit, TrapKind::StackOverflow, TrapKind::TooDeep]);
        assert_eq!(end(None).trap.unwrap(), Trap { kind: TrapKind::Abort, message: "unreachable".into() });
        assert_eq!(describe(None, None), Ending { exit: 0, trap: None });
        let exception = Thrown { message: "wasm exception".into(), exception: true, ..Thrown::default() };
        let trap = describe(None, Some(&exception)).trap.unwrap();
        assert_eq!(trap.message, "uncaught exception, thrown outside main");
    }
}
