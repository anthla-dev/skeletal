use common::files::SOURCE;
use common::text::{first_units, trim};
use serde::{Deserialize, Serialize};

const MOST: usize = 200;
const LONGEST: usize = 500;
const FIRST_COLUMN: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct Diagnostic {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    pub line: u32,
    pub column: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_line: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_column: Option<u32>,
    pub severity: Severity,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Log<'a> {
    pub messages: Vec<Diagnostic>,
    pub first_error: Option<&'a str>,
    pub memory_needed: Option<u32>,
    pub blames_precompiled_headers: bool,
}

fn number(text: &str) -> Option<(u32, &str)> {
    let (digits, rest) = text.split_once(':')?;
    let is_number = !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit());
    is_number.then(|| Some((digits.parse().ok()?, rest))).flatten()
}

fn message(line: &str, is_ours: impl Fn(&str) -> bool) -> Option<Diagnostic> {
    let (path, rest) = trim(line).split_once(':')?;
    let name = path.rsplit_once('/').map_or(path, |(_, name)| name);
    let file = Some(name).filter(|name| *name != SOURCE);
    if file.is_some_and(|file| !is_ours(file)) {
        return None;
    }
    let (line, rest) = number(rest)?;
    let (column, rest) = number(rest).unwrap_or((FIRST_COLUMN, rest));
    let (label, text) = rest.split_once(':')?;
    let severity = match trim(label) {
        "error" | "fatal error" => Severity::Error,
        "warning" => Severity::Warning,
        _ => return None,
    };
    let message = first_units(trim(text), LONGEST).into();
    Some(Diagnostic { file: file.map(String::from), line, column, end_line: None, end_column: None, severity, message })
}

fn memory_needed(log: &str) -> Option<u32> {
    let (_, after) = log.split_once("maximum memory too small, ")?;
    after.split_once(" bytes needed")?.0.parse().ok()
}

pub fn read_log(log: &str, is_ours: impl Fn(&str) -> bool) -> Log<'_> {
    Log {
        messages: log.lines().filter_map(|line| message(line, &is_ours)).take(MOST).collect(),
        first_error: log.lines().find(|line| line.contains("error:")).map(trim),
        memory_needed: memory_needed(log),
        blames_precompiled_headers: ["precompiled file", "precompiled header", "PCH file", "AST file"]
            .iter()
            .any(|words| log.contains(words)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_and_warnings_about_our_files_are_kept_with_their_place() {
        let log = [
            "main.cpp:3:9: error: cannot initialize a variable of type 'int' with an lvalue of type 'const char[2]'",
            "    3 |     int x = \"a\";",
            "/work/lib.h:5:1: warning: unused variable 'y' [-Wunused-variable]\r",
            "In file included from main.cpp:1:",
            "main.cpp:2:1: note: declared here",
            "brute.cpp:2:1: error: not ours",
            "main.cpp:7: fatal error: too many errors emitted",
            "main.cpp:8:2: error: this warning: is an error",
            "clang++: error: linker command failed",
        ]
        .join("\n");
        let found = read_log(&log, |file| file == "lib.h").messages;
        let places: Vec<_> = found.iter().map(|m| (m.file.as_deref(), m.line, m.column, m.severity)).collect();
        assert_eq!(
            places,
            [
                (None, 3, 9, Severity::Error),
                (Some("lib.h"), 5, 1, Severity::Warning),
                (None, 7, 1, Severity::Error),
                (None, 8, 2, Severity::Error),
            ]
        );
        assert_eq!(found[1].message, "unused variable 'y' [-Wunused-variable]");
        assert_eq!(found[3].message, "this warning: is an error");
    }

    #[test]
    fn a_flood_of_messages_is_cut() {
        let log = format!("main.cpp:1:1: error: {}\n", "x".repeat(900)).repeat(300);
        let found = read_log(&log, |_| true).messages;
        assert_eq!((found.len(), found[0].message.len()), (200, 500));
    }

    #[test]
    fn what_the_linker_says_about_memory_is_read_too() {
        let log = "wasm-ld: error: maximum memory too small, 536870912 bytes needed\n";
        let read = read_log(log, |_| true);
        assert_eq!(read.memory_needed, Some(536_870_912));
        assert_eq!(read.first_error, Some("wasm-ld: error: maximum memory too small, 536870912 bytes needed"));
        assert!(read.messages.is_empty() && !read.blames_precompiled_headers);
        assert!(read_log("fatal error: malformed or corrupted AST file: 'x'", |_| true).blames_precompiled_headers);
        assert_eq!(read_log("maximum memory too small, many bytes needed", |_| true).memory_needed, None);
    }
}
