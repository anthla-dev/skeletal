use common::text::{trim, trim_end};
use serde::Serialize;

use crate::cursor::Cursor;
use crate::plain;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct Sample {
    pub input: String,
    pub expected: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Heading {
    Examples,
    Input,
    Output,
    Copy,
    End,
}

const COPY: &[&str] = &["copy", "скопировать"];

fn heading(line: &str) -> Option<Heading> {
    let line = Cursor(trim(line));
    let is = |words: &[&str]| line.words(words).is_some_and(Cursor::is_at_end);
    let labels = |words: &[&str]| {
        let after = line.words(words)?.space();
        Some(after.is_at_end() || after.words(COPY).is_some_and(Cursor::is_at_end))
    };
    if is(&["examples", "example", "примеры", "пример"]) {
        Some(Heading::Examples)
    } else if labels(&["input", "входные данные"]) == Some(true) {
        Some(Heading::Input)
    } else if labels(&["output", "выходные данные"]) == Some(true) {
        Some(Heading::Output)
    } else if is(COPY) {
        Some(Heading::Copy)
    } else if is(&["note", "примечание"]) || line.words(&["codeforces (c)", "codeforces ©"]).is_some() {
        Some(Heading::End)
    } else {
        None
    }
}

pub(crate) fn clean(text: &str) -> String {
    let text = plain(text);
    let mut kept = trim_end(&text);
    while let Some((line, rest)) = kept.split_once('\n') {
        if line.contains(|c| c != ' ' && c != '\t') {
            break;
        }
        kept = rest;
    }
    kept.into()
}

fn after_examples<'a, 'b>(lines: &'b [&'a str]) -> &'b [&'a str] {
    let mut next_is_input = false;
    for (at, line) in lines.iter().enumerate().rev().filter(|(_, line)| !trim(line).is_empty()) {
        match heading(line) {
            Some(Heading::Examples) if next_is_input => return lines.get(at + 1..).unwrap_or_default(),
            found => next_is_input = found == Some(Heading::Input),
        }
    }
    &[]
}

pub(crate) fn samples(lines: &[&str]) -> Vec<Sample> {
    let mut inputs: Vec<Vec<&str>> = Vec::new();
    let mut outputs: Vec<Vec<&str>> = Vec::new();
    let mut in_output = false;
    for line in after_examples(lines) {
        let found = heading(line);
        match found {
            Some(Heading::End) => break,
            Some(Heading::Input) => {
                inputs.push(Vec::new());
                outputs.push(Vec::new());
                in_output = false;
            }
            Some(Heading::Output) => in_output = true,
            _ => {
                let into = if in_output { &mut outputs } else { &mut inputs };
                let is_button =
                    |text: &Vec<&str>| found == Some(Heading::Copy) && text.iter().all(|line| line.is_empty());
                if let Some(text) = into.last_mut().filter(|text| !is_button(text)) {
                    text.push(line);
                }
            }
        }
    }
    let text = |lines: &Vec<&str>| clean(&lines.join("\n"));
    inputs.iter().zip(&outputs).map(|(input, output)| Sample { input: text(input), expected: text(output) }).collect()
}
