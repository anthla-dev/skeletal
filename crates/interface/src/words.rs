use std::cmp::Ordering;
use std::iter::Peekable;
use std::str::Chars;

use common::number::{show, show_one_decimal};
use common::text::bytes;
use judge::Verdict;
use source::Standard;

pub(crate) fn count(number: usize) -> String {
    let digits = number.to_string();
    let mut grouped = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

pub(crate) fn size(units: usize) -> String {
    bytes(u32::try_from(units).unwrap_or(u32::MAX).into())
}

pub(crate) fn time(ms: f64) -> String {
    format!("{} ms", show(ms))
}

pub(crate) fn memory(kb: f64) -> String {
    if kb >= 1024.0 { format!("{} MB", show_one_decimal(kb / 1024.0)) } else { format!("{} KB", show(kb)) }
}

pub(crate) fn place(file: Option<&str>, line: u32) -> String {
    file.map_or_else(|| format!("Line {line}"), |file| format!("{file}, line {line}"))
}

pub(crate) fn lines(file: Option<&str>, line: u32, to: u32) -> String {
    let lines = if to > line { format!("lines {line}–{to}") } else { format!("line {line}") };
    file.map_or_else(|| lines.clone(), |file| format!("{lines} of {file}"))
}

pub(crate) fn with_last_words_together(text: &str) -> String {
    match text.rsplit_once(' ') {
        Some((before, last)) if !last.is_empty() => format!("{before}\u{A0}{last}"),
        _ => text.into(),
    }
}

pub(crate) const fn standard(standard: Standard) -> &'static str {
    match standard {
        Standard::Cpp20 => "C++20",
        Standard::Cpp23 => "C++23",
    }
}

pub(crate) const fn tone(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Accepted => "tone-ac",
        Verdict::Slow => "tone-slow",
        Verdict::WrongAnswer => "tone-wa",
        Verdict::TimeLimit => "tone-tle",
        Verdict::IdlenessLimit => "tone-ile",
        Verdict::MemoryLimit => "tone-mle",
        Verdict::OutputLimit => "tone-ole",
        Verdict::RuntimeError => "tone-re",
        Verdict::CompilationError => "tone-ce",
        Verdict::Unchecked => "tone-ran",
        Verdict::JudgeError => "tone-ie",
        Verdict::Skipped => "tone-skip",
    }
}

fn number(rest: &mut Peekable<Chars<'_>>) -> Option<String> {
    let digits: String = std::iter::from_fn(|| rest.next_if(char::is_ascii_digit)).collect();
    (!digits.is_empty()).then(|| digits.trim_start_matches('0').into())
}

pub(crate) fn by_name(one: &str, other: &str) -> Ordering {
    let (mut ones, mut others) = (one.chars().peekable(), other.chars().peekable());
    loop {
        let order = match (number(&mut ones), number(&mut others)) {
            (Some(one), Some(other)) => one.len().cmp(&other.len()).then_with(|| one.cmp(&other)),
            (None, None) => match (ones.next(), others.next()) {
                (None, None) => return other.cmp(one),
                (one, other) => {
                    let kind = |letter: Option<char>| letter.map(|c| (c.is_alphabetic(), c.to_ascii_lowercase()));
                    kind(one).cmp(&kind(other))
                }
            },
            (one, _) => {
                let next = if one.is_some() { others.peek() } else { ones.peek() };
                let is_before = next.is_some_and(|letter| letter.is_alphabetic());
                if one.is_some() == is_before { Ordering::Less } else { Ordering::Greater }
            }
        };
        if order.is_ne() {
            return order;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_numbers_are_grouped_by_thousands() {
        assert_eq!([0, 999, 1000, 65_536, 2_000_000].map(count), ["0", "999", "1,000", "65,536", "2,000,000"]);
    }

    #[test]
    fn times_and_memory_have_their_units() {
        assert_eq!([0.0, 12.0].map(time), ["0 ms", "12 ms"]);
        assert_eq!([0.0, 1023.0, 1024.0, 3700.0].map(memory), ["0 KB", "1023 KB", "1.0 MB", "3.6 MB"]);
    }

    #[test]
    fn lines_are_named_with_their_file_when_it_is_not_the_solution() {
        assert_eq!([place(None, 3), place(Some("lib.h"), 3)], ["Line 3", "lib.h, line 3"]);
        assert_eq!([lines(None, 3, 3), lines(None, 3, 5)], ["line 3", "lines 3–5"]);
        assert_eq!(lines(Some("lib.h"), 3, 5), "lines 3–5 of lib.h");
    }

    #[test]
    fn the_last_word_of_a_sentence_is_never_alone_on_a_line() {
        assert_eq!(["a b c", "one", "", "end "].map(with_last_words_together), ["a b\u{A0}c", "one", "", "end "]);
    }

    #[test]
    fn names_are_sorted_as_people_would() {
        let mut names =
            ["in10", "b.h", "in2", "A.txt", "in1", "a.txt", "In3", "_x", "in", "7", "in01", "in1.txt", "long.h"];
        names.sort_unstable_by(|one, other| by_name(one, other));
        let expected =
            ["_x", "7", "a.txt", "A.txt", "b.h", "in", "in1", "in01", "in1.txt", "in2", "In3", "in10", "long.h"];
        assert_eq!(names, expected);
    }
}
