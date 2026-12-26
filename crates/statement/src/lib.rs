#![forbid(unsafe_code)]

mod cursor;
mod link;
mod samples;

pub use link::{LINK_START, read_link};
pub use samples::Sample;

use common::number::whole;
use common::text::{first_units, is_space, trim, unix_newlines};
use judge::Checker;
use serde::Serialize;

use cursor::{Cursor, is_word};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Statement {
    pub name: String,
    pub time_limit_ms: Option<u32>,
    pub memory_limit_mb: Option<u32>,
    pub checker: Option<Checker>,
    pub eps: Option<f64>,
    pub io_files: Vec<String>,
    pub samples: Vec<Sample>,
}

const HEADER_UNITS: usize = 200;
const FROM_VERB: usize = 100;
const FROM_ERROR: usize = 150;

fn plain(text: &str) -> String {
    let visible = |c: &char| !matches!(c, '\u{200B}' | '\u{FEFF}');
    let space = |c| if matches!(c, '\u{A0}' | '\u{2000}'..='\u{200A}' | '\u{202F}') { ' ' } else { c };
    unix_newlines(text).chars().filter(visible).map(space).collect()
}

fn limit<'a>(text: &'a str, label: &[&str]) -> Option<(Cursor<'a>, f64, Cursor<'a>)> {
    let labelled = |at: Cursor<'a>| at.words(label)?.take(|c| c == ':' || is_space(c)).1.number();
    let (label, (number, rest)) = Cursor(text).find(labelled)?;
    Some((label, number, rest.space()))
}

fn file_name<'a>(header: Cursor<'a>, label: &[&str]) -> Option<String> {
    let named = |at: Cursor<'a>| {
        let (name, rest) = at.words(label)?.space().some(|c| is_word(c) || c == '-')?;
        let (extension, _) = rest.one(&['.'])?.some(is_word)?;
        Some(format!("{name}.{extension}"))
    };
    header.find(named).map(|(_, name)| name)
}

fn power_of_ten(at: Cursor) -> Option<u8> {
    let digits = at.words(&["1e-"]).or_else(|| {
        let after = at.words(&["10"])?.space().maybe('^').space().maybe('{').space();
        after.one(&['-', '−', '–']).map(Cursor::space)
    })?;
    let (first, rest) = digits.step()?;
    let first = first.to_digit(10)?;
    let power = rest.step().and_then(|(c, _)| c.to_digit(10)).map_or(first, |second| 10 * first + second);
    u8::try_from(power).ok()
}

fn tolerance(text: &str) -> Option<u8> {
    let after_error = |at: Cursor| at.words(&["error", "погрешност"])?.within(FROM_ERROR, power_of_ten);
    text.split('.').find_map(|sentence| Cursor(sentence).find(after_error)).map(|(_, power)| power)
}

fn takes_any_letter_case(sentence: &str) -> bool {
    let phrase = |at: Cursor| {
        let after = at.words(&["in any case", "in any letter case"])?;
        (!after.step().is_some_and(|(c, _)| is_word(c))).then_some(())
    };
    let said = |at: Cursor| {
        at.words(&["в любом регистре"])
            .map(drop)
            .or_else(|| at.words(&["print", "output", "write"])?.within(FROM_VERB, phrase))
    };
    Cursor(sentence).find(said).is_some()
}

fn is_interactive(line: &str) -> bool {
    Cursor(trim(line)).words(&["interaction", "протокол взаимодействия"]).is_some_and(Cursor::is_at_end)
}

fn name_before(text: &str, label: Cursor) -> String {
    let before = text.get(..text.len() - label.0.len()).unwrap_or_default();
    before.split('\n').map(trim).rfind(|line| !line.is_empty()).unwrap_or_default().into()
}

pub fn read(copied: &str) -> Option<Statement> {
    let text = plain(copied);
    let lines: Vec<&str> = text.split('\n').collect();
    let time = limit(&text, &["time limit per test", "ограничение по времени на тест"]);
    let samples = samples::samples(&lines);
    if time.is_none() && samples.is_empty() {
        return None;
    }
    let memory = limit(&text, &["memory limit per test", "ограничение по памяти на тест"]);
    let power = tolerance(&text);
    let checker = if lines.iter().any(|line| is_interactive(line)) {
        Some(Checker::Interactive)
    } else if power.is_some() {
        Some(Checker::Float)
    } else if text.split(['.', '\n']).any(takes_any_letter_case) {
        Some(Checker::TokensCi)
    } else {
        None
    };
    let header = Cursor(memory.map_or("", |(label, ..)| first_units(label.0, HEADER_UNITS)));
    let milliseconds =
        |rest: Cursor| if rest.words(&["ms", "milli", "мс", "милли"]).is_some() { 1.0 } else { 1000.0 };
    let megabytes = |rest: Cursor| {
        if rest.words(&["k", "к"]).is_some() {
            1.0 / 1024.0
        } else if rest.words(&["g", "г"]).is_some() {
            1024.0
        } else {
            1.0
        }
    };
    Some(Statement {
        name: time.map_or_default(|(label, ..)| name_before(&text, label)),
        time_limit_ms: time.map(|(_, number, rest)| whole(number * milliseconds(rest))),
        memory_limit_mb: memory.map(|(_, number, rest)| whole(number * megabytes(rest))),
        checker,
        eps: power.filter(|_| checker == Some(Checker::Float)).and_then(|power| format!("1e-{power}").parse().ok()),
        io_files: [&["input", "ввод"], &["output", "вывод"]]
            .iter()
            .filter_map(|label| file_name(header, *label))
            .collect(),
        samples,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const WATERMELON: &str = "Codeforces

    HOME
    PROBLEMSET

Pay attention: the next round has examples and a time limit.

A. Watermelon
time limit per test
1 second
memory limit per test
64 megabytes
input
standard input
output
standard output

One hot summer day Pete and his friend Billy decided to buy a watermelon.
Input

The first (and the only) input line contains integer number w.
Output

Print YES, if the boys can divide the watermelon into two parts.
Examples
Input
Copy
8
Output
Copy
YES

Input
Copy
5 1

  7
Output
Copy
NO
Note

For example, the boys can divide the watermelon into two parts of 2 and 6 kilos.

Codeforces (c) Copyright 2010-2026 Mike Mirzayanov";

    const RUSSIAN: &str = "B. Простая задача
ограничение по времени на тест2.5 секунды
ограничение по памяти на тест256 мегабайт
вводстандартный ввод
выводстандартный вывод

Вы можете выводить каждую букву в любом регистре.

Входные данные
Первая строка содержит число.

Выходные данные
Выведите ответ.

Пример
Входные данныеСкопировать
1\u{A0}2
Выходные данныеСкопировать
Да
Codeforces (c) Copyright 2010-2026 Михаил Мирзаянов
Время на сервере: 10:00";

    fn sample(input: &str, expected: &str) -> Sample {
        Sample { input: input.into(), expected: expected.into() }
    }

    fn statement(body: &str) -> Statement {
        read(&format!("C. Test\ntime limit per test\n2 seconds\nmemory limit per test\n256 megabytes\n{body}\nExample\nInput\n1\nOutput\n2\n")).unwrap()
    }

    #[test]
    fn a_copied_page_gives_its_name_limits_and_samples_whatever_else_is_on_it() {
        let expected = Statement {
            name: "A. Watermelon".into(),
            time_limit_ms: Some(1000),
            memory_limit_mb: Some(64),
            checker: None,
            eps: None,
            io_files: Vec::new(),
            samples: vec![sample("8", "YES"), sample("5 1\n\n  7", "NO")],
        };
        assert_eq!(read(WATERMELON), Some(expected.clone()));
        assert_eq!(read(&WATERMELON.replace('\n', "\r\n")), Some(expected));
    }

    #[test]
    fn a_page_can_be_in_russian_with_labels_that_run_into_their_values() {
        let read = read(RUSSIAN).unwrap();
        assert_eq!(
            (read.name.as_str(), read.time_limit_ms, read.memory_limit_mb),
            ("B. Простая задача", Some(2500), Some(256))
        );
        assert_eq!((read.checker, read.samples), (Some(Checker::TokensCi), vec![sample("1 2", "Да")]));
    }

    #[test]
    fn a_page_can_be_only_the_examples() {
        let read = read("Example\nInputCopy\n3\nOutputCopy\n4\n").unwrap();
        assert_eq!((read.name.as_str(), read.time_limit_ms, read.samples), ("", None, vec![sample("3", "4")]));
    }

    #[test]
    fn other_text_is_not_a_statement_however_long_it_is() {
        for text in ["", "int main() {}", "Input\n1\nOutput\n2", "Examples\nare useful"] {
            assert_eq!(read(text), None);
        }
        for text in
            ["x".repeat(3_000_000), "\n".repeat(500_000), "error 10".repeat(100_000), "print in any ".repeat(100_000)]
        {
            assert_eq!(read(&text), None);
        }
    }

    #[test]
    fn units_are_read() {
        let limits = |time: &str, memory: &str| {
            let read = read(&format!("A\ntime limit per test: {time}\nmemory limit per test: {memory}\n")).unwrap();
            (read.time_limit_ms.unwrap(), read.memory_limit_mb.unwrap())
        };
        assert_eq!(limits("500 ms", "1 gigabyte"), (500, 1024));
        assert_eq!(limits("0,5 с", "65536 KB"), (500, 64));
        assert_eq!(limits("250 миллисекунд", "1 ГБ"), (250, 1024));
        assert_eq!(limits(&"9".repeat(400), "256"), (u32::MAX, 256));
    }

    #[test]
    fn a_page_can_name_the_files_a_program_reads_and_writes() {
        let page = "A. Files\ntime limit per test\n1 second\nmemory limit per test\n256 megabytes\ninput\ninput.txt\noutputoutput.txt\nCopy data.txt twice.\n";
        assert_eq!(read(page).unwrap().io_files, ["input.txt", "output.txt"]);
        assert_eq!(statement("input\nstandard input\noutput\nstandard output").io_files.len(), 0);
    }

    #[test]
    fn a_page_says_how_to_compare_the_output() {
        let compares = |body: &str| {
            let read = statement(body);
            (read.checker, read.eps)
        };
        for body in [
            "Print the sum.",
            "In any case, print the sum.",
            "Print the sum. It is in any case small.",
            "Print the answer in any cases.",
            "The absolute value of each number does not exceed 10^9.",
            "The error is small. Print 10^-6.",
        ] {
            assert_eq!(compares(body), (None, None), "{body}");
        }
        for body in [
            "You can print each letter in any case (upper or lower).",
            "You can output the answer in any case (for example, \"yEs\" and \"yes\" are positive).",
            "You may WRITE it in any letter case",
        ] {
            assert_eq!(compares(body), (Some(Checker::TokensCi), None), "{body}");
        }
        for (body, eps) in [
            ("Your answer is correct if its absolute or relative error does not exceed 10−6.", 1e-6),
            ("The relative or absolute error should not exceed $$$10^{-9}$$$.", 1e-9),
            ("Абсолютная или относительная погрешность не должна превосходить 10 - 4.", 1e-4),
            ("An error of 1e-12 is fine, and so is one of 1e-3.", 1e-12),
        ] {
            assert_eq!(compares(body), (Some(Checker::Float), Some(eps)), "{body}");
        }
        let interactive = compares("Interaction\nPrint each letter in any case. The error is at most 1e-6.");
        assert_eq!(interactive, (Some(Checker::Interactive), None));
    }

    proptest! {
        #[test]
        fn any_text_can_be_read(text in r"([ -~\n]|Examples?\n|Input\n|Output\n|Copy\n|Note\n|time limit per test|memory limit per test|error|10\^|é){0,40}") {
            read(&text);
        }

        #[test]
        fn samples_come_out_as_they_went_in(pairs in prop::collection::vec(("[0-9][0-9 \n]{0,20}[0-9]", "[a-z]{1,9}[xyz]"), 1..5)) {
            let example = |(input, output): &(String, String)| format!("Input\nCopy\n{input}\nOutput\nCopy\n{output}\n");
            let examples = pairs.iter().map(example).collect::<Vec<_>>().concat();
            let expected: Vec<Sample> = pairs.iter().map(|(input, output)| sample(input, output)).collect();
            prop_assert_eq!(read(&format!("Examples\n{examples}Note\n")).unwrap().samples, expected);
        }
    }
}
