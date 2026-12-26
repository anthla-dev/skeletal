#![forbid(unsafe_code)]

mod answer;
mod request;

pub use answer::{Answer, signal};
pub use request::{Build, Code, SourceFile, quoted};

use std::fmt::Write;

use serde::{Deserialize, Serialize};

pub const HOST: &str = "godbolt.org";

pub const KILLED: i32 = 137;

pub const CORE_SLOWDOWN: u32 = 2;

pub const OUTPUT_CUT: &str = "godbolt.org keeps only 32 KB of a program's output, so it stopped the program there";

pub const MEMORY_CUT: &str =
    "godbolt.org gives a program only 200 MB of memory, and most likely stopped this one for using more";

const NAME: &str = "Compiler Explorer (godbolt.org)";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Gcc {
    pub id: &'static str,
    pub version: &'static str,
}

pub const GCC: Gcc = Gcc { id: "g162", version: "16.2" };

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum Standard {
    #[serde(rename = "c++20")]
    Cpp20,
    #[serde(rename = "c++23")]
    Cpp23,
}

impl Standard {
    pub const ALL: [Self; 2] = [Self::Cpp20, Self::Cpp23];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Cpp20 => "c++20",
            Self::Cpp23 => "c++23",
        }
    }

    pub const fn on_codeforces(self) -> Gcc {
        match self {
            Self::Cpp20 => Gcc { id: "g132", version: "13.2" },
            Self::Cpp23 => Gcc { id: "g142", version: "14.2" },
        }
    }
}

pub const COMMANDS: [(&str, Gcc); 4] = [
    ("g++", GCC),
    ("c++", GCC),
    ("g++-13", Standard::Cpp20.on_codeforces()),
    ("g++-14", Standard::Cpp23.on_codeforces()),
];

pub fn compiler(command: &str) -> Option<Gcc> {
    COMMANDS.iter().find(|(name, _)| *name == command).map(|&(_, gcc)| gcc)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    Unreachable,
    Refused { status: u16, retry_after: Option<String> },
    Answered(String),
}

impl Reply {
    pub fn read(&self, name: &str) -> Result<Answer, String> {
        match self {
            Self::Unreachable => Err(format!("couldn't reach {NAME}; check your connection. Run works without it.")),
            Self::Refused { status, retry_after } => Err(refusal(*status, retry_after.as_deref())),
            Self::Answered(body) => Answer::read(body, name).ok_or_else(|| unreadable(body)),
        }
    }
}

fn refusal(status: u16, retry_after: Option<&str>) -> String {
    match status {
        429 => {
            let mut text = format!("{NAME} is busy; try again ");
            match retry_after.filter(|wait| !wait.is_empty() && wait.bytes().all(|b| b.is_ascii_digit())) {
                Some(seconds) => write!(text, "in {seconds} s").unwrap_or_default(),
                None => text.push_str("in a moment"),
            }
            text
        }
        413 => format!("the code and input are too big for {NAME} to take"),
        500.. => format!("{NAME} had a problem (HTTP {status}); try again in a moment"),
        _ => format!("{NAME} turned the request down (HTTP {status})"),
    }
}

fn unreadable(body: &str) -> String {
    if serde_json::from_str::<serde::de::IgnoredAny>(body).is_ok() {
        format!("{NAME} sent an answer Skeletal couldn't read")
    } else {
        format!("{NAME}'s answer was cut off or wasn't JSON; try again")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_is_explained() {
        let refused = [
            (429, Some("7"), "Compiler Explorer (godbolt.org) is busy; try again in 7 s"),
            (429, Some("soon"), "Compiler Explorer (godbolt.org) is busy; try again in a moment"),
            (429, None, "Compiler Explorer (godbolt.org) is busy; try again in a moment"),
            (413, None, "the code and input are too big for Compiler Explorer (godbolt.org) to take"),
            (502, None, "Compiler Explorer (godbolt.org) had a problem (HTTP 502); try again in a moment"),
            (400, None, "Compiler Explorer (godbolt.org) turned the request down (HTTP 400)"),
        ];
        for (status, retry_after, text) in refused {
            assert_eq!(refusal(status, retry_after), text);
        }
        let read = |body: &str| Reply::Answered(body.into()).read("main.cpp");
        assert!(read("<html>").unwrap_err().contains("cut off or wasn't JSON"));
        assert!(read("{\"asm\":[]}").unwrap_err().contains("couldn't read"));
        assert_eq!(read("{\"code\":3}").unwrap().code, 3);
        assert!(Reply::Unreachable.read("").unwrap_err().contains("check your connection"));
        let busy = Reply::Refused { status: 429, retry_after: Some("7".into()) };
        assert!(busy.read("").unwrap_err().ends_with("try again in 7 s"));
    }

    #[test]
    fn standards_are_written_as_the_compiler_takes_them() {
        for standard in Standard::ALL {
            assert_eq!(serde_json::to_string(&standard).unwrap(), format!("\"{}\"", standard.name()));
        }
    }

    #[test]
    fn each_command_names_its_compiler() {
        assert_eq!(
            COMMANDS.map(|(name, gcc)| (name, gcc.id)),
            [("g++", "g162"), ("c++", "g162"), ("g++-13", "g132"), ("g++-14", "g142"),]
        );
        assert_eq!(compiler("g++-13"), Some(Standard::Cpp20.on_codeforces()));
        assert_eq!(compiler("toString"), None);
    }
}
