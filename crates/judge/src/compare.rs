use std::iter::zip;

use common::number::show_three_digits;
use common::text::{clip, is_blank, lines, plural, trim_end};
use serde::{Deserialize, Serialize};

const SHOWN: usize = 60;
const ROUNDING: f64 = 1e-15;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Checker {
    Tokens,
    TokensCi,
    Float,
    Lines,
    Exact,
    Custom,
    Interactive,
}

impl Checker {
    pub const ALL: [Self; 7] =
        [Self::Tokens, Self::TokensCi, Self::Float, Self::Lines, Self::Exact, Self::Custom, Self::Interactive];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Tokens => "tokens",
            Self::TokensCi => "tokens_ci",
            Self::Float => "float",
            Self::Lines => "lines",
            Self::Exact => "exact",
            Self::Custom => "custom",
            Self::Interactive => "interactive",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Tokens => "Tokens (whitespace ignored)",
            Self::TokensCi => "Tokens, ignore case",
            Self::Float => "Numbers with tolerance",
            Self::Lines => "Lines, ignore trailing spaces",
            Self::Exact => "Exact",
            Self::Custom => "Any right answer, with checker.cpp",
            Self::Interactive => "Interactive, with interactor.cpp",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Comparison {
    pub ok: bool,
    pub message: String,
    pub expected_line: Option<usize>,
    pub actual_line: Option<usize>,
}

impl Comparison {
    fn same(message: String) -> Self {
        Self { ok: true, message, expected_line: None, actual_line: None }
    }

    fn differs(message: String, expected_line: Option<usize>, actual_line: Option<usize>) -> Self {
        Self { ok: false, message, expected_line, actual_line }
    }
}

#[derive(Debug, Clone, Copy)]
struct Token<'a> {
    text: &'a str,
    line: usize,
}

#[derive(Debug, Clone)]
struct Tokens<'a> {
    text: &'a str,
    at: usize,
    line: usize,
}

impl<'a> Tokens<'a> {
    fn new(text: &'a str) -> Self {
        Self { text, at: 0, line: 0 }
    }
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        let bytes = self.text.as_bytes();
        let mut start = self.at;
        loop {
            match *bytes.get(start)? {
                b'\n' if start == 0 || bytes.get(start - 1) != Some(&b'\r') => self.line += 1,
                b'\r' => self.line += 1,
                byte if is_blank(byte) => {}
                _ => break,
            }
            start += 1;
        }
        let length = bytes.get(start..)?.iter().position(|&byte| is_blank(byte)).unwrap_or(bytes.len() - start);
        self.at = start + length;
        Some(Token { text: self.text.get(start..self.at)?, line: self.line })
    }
}

fn ordinal(number: usize) -> String {
    let suffix = match (number % 100, number % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{number}{suffix}")
}

fn as_number(token: &str) -> Option<f64> {
    let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
    let unsigned = token.strip_prefix(['+', '-']).unwrap_or(token);
    let whole = digits(unsigned);
    let mut rest = unsigned.get(whole..)?;
    let mut fraction = 0;
    if let Some(after) = rest.strip_prefix('.') {
        fraction = digits(after);
        rest = after.get(fraction..)?;
    }
    if whole + fraction == 0 {
        return None;
    }
    if let Some(after) = rest.strip_prefix(['e', 'E']) {
        let exponent = after.strip_prefix(['+', '-']).unwrap_or(after);
        if exponent.is_empty() || digits(exponent) != exponent.len() {
            return None;
        }
    } else if !rest.is_empty() {
        return None;
    }
    token.parse().ok()
}

enum Match {
    Same,
    Different,
    TooFar(f64),
}

fn near(expected: f64, actual: f64, tolerance: f64) -> Match {
    let error = if expected.is_finite() && actual.is_finite() { (actual - expected).abs() } else { f64::INFINITY };
    let close = if error.is_finite() {
        error <= tolerance + ROUNDING || error <= tolerance * expected.abs() + ROUNDING
    } else {
        expected == actual
    };
    if close { Match::Same } else { Match::TooFar(error) }
}

fn match_tokens(checker: Checker, tolerance: f64, expected: &str, actual: &str) -> Match {
    if expected == actual {
        return Match::Same;
    }
    let same = match checker {
        Checker::TokensCi if expected.is_ascii() && actual.is_ascii() => expected.eq_ignore_ascii_case(actual),
        Checker::TokensCi => expected.to_lowercase() == actual.to_lowercase(),
        Checker::Float => match (as_number(expected), as_number(actual)) {
            (Some(expected), Some(actual)) => return near(expected, actual, tolerance),
            _ => false,
        },
        _ => false,
    };
    if same { Match::Same } else { Match::Different }
}

fn compare_tokens(checker: Checker, tolerance: f64, expected: &str, actual: &str) -> Comparison {
    let short = |token: Token<'_>| clip(token.text, SHOWN).into_owned();
    let (mut wanted, mut printed) = (Tokens::new(expected), Tokens::new(actual));
    let mut count = 0;
    loop {
        let (want, got) = match (wanted.next(), printed.next()) {
            (None, None) => return Comparison::same(format!("{} match", plural(count, "token"))),
            (None, Some(got)) => {
                let message = format!("extra output: expected {count} tokens, found more (next: '{}')", short(got));
                return Comparison::differs(message, None, Some(got.line));
            }
            (Some(want), None) => {
                let message = format!("output ended early: expected token {} '{}'", count + 1, short(want));
                return Comparison::differs(message, Some(want.line), None);
            }
            (Some(want), Some(got)) => (want, got),
        };
        count += 1;
        let message = match match_tokens(checker, tolerance, want.text, got.text) {
            Match::Same => continue,
            Match::Different => {
                format!("{} token differs: expected '{}', found '{}'", ordinal(count), short(want), short(got))
            }
            Match::TooFar(error) => format!(
                "{} number differs: expected {}, found {} (error {} > {})",
                ordinal(count),
                short(want),
                short(got),
                show_three_digits(error),
                show_three_digits(tolerance)
            ),
        };
        return Comparison::differs(message, Some(want.line), Some(got.line));
    }
}

fn compare_lines<'a>(
    expected: impl Iterator<Item = &'a str> + Clone,
    actual: impl Iterator<Item = &'a str> + Clone,
) -> Comparison {
    let words = |line: &'a str| line.split(|c: char| c.is_ascii() && is_blank(c as u8)).filter(|word| !word.is_empty());
    for (at, (want, got)) in zip(expected.clone(), actual.clone()).enumerate() {
        if want != got {
            let hint = if words(want).eq(words(got)) { " (whitespace differs)" } else { "" };
            let (want, got) = (clip(want, SHOWN), clip(got, SHOWN));
            let message = format!("line {} differs{hint}: expected '{want}', found '{got}'", at + 1);
            return Comparison::differs(message, Some(at), Some(at));
        }
    }
    let (want, got) = (expected.count(), actual.count());
    if want == got {
        Comparison::same(format!("{} match", plural(want, "line")))
    } else {
        let at = Some(want.min(got));
        Comparison::differs(format!("expected {want} lines, found {got}"), at, at)
    }
}

pub fn compare(checker: Checker, tolerance: f64, expected: &str, actual: &str) -> Comparison {
    match checker {
        Checker::Tokens | Checker::TokensCi | Checker::Float => compare_tokens(checker, tolerance, expected, actual),
        Checker::Lines => {
            let trimmed = |text| Some(trim_end(text)).filter(|text| !text.is_empty()).into_iter().flat_map(lines);
            compare_lines(trimmed(expected).map(trim_end), trimmed(actual).map(trim_end))
        }
        Checker::Exact | Checker::Custom | Checker::Interactive => {
            let compared = compare_lines(lines(expected), lines(actual));
            if compared.ok { Comparison::same("outputs are identical".into()) } else { compared }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::text::unix_newlines;
    use proptest::prelude::*;

    fn with(checker: Checker) -> impl Fn(&str, &str) -> Comparison {
        move |expected, actual| compare(checker, 1e-6, expected, actual)
    }

    fn places(found: &Comparison) -> (Option<usize>, Option<usize>) {
        (found.expected_line, found.actual_line)
    }

    #[test]
    fn tokens_ignore_how_they_are_spaced() {
        let tokens = with(Checker::Tokens);
        for (expected, actual) in [
            ("1 2\n3\n", "1\n2 3"),
            ("1 2 3\n", "  1   2\t3  \n\n\n"),
            ("a\r\nb\r\n", "a\nb\n"),
            ("", ""),
            ("a", "\x0Ba\x0C"),
        ] {
            assert!(tokens(expected, actual).ok);
        }
        assert!(!tokens("", "x").ok);
        assert!(!tokens("a\u{A0}b", "a b").ok);
    }

    #[test]
    fn a_wrong_token_is_named_with_its_lines() {
        let tokens = with(Checker::Tokens);
        let found = tokens("1 2\n3 4\n", "1 2\n3 5\n");
        assert_eq!(found, Comparison::differs("4th token differs: expected '4', found '5'".into(), Some(1), Some(1)));
        assert_eq!(places(&tokens("1 2\n\n\n3 4 5\n6\n", "1 2\n\n\n3 4 5\n7\n")), (Some(4), Some(4)));
        assert_eq!(places(&tokens("a\nb c d e f\ng", "a b c d e f\nh")), (Some(2), Some(1)));
        assert_eq!(places(&tokens("a\r\nb\rc\n\nd", "a\nb\nc\n\r\nx")), (Some(4), Some(4)));
    }

    #[test]
    fn missing_and_extra_tokens_are_counted() {
        let tokens = with(Checker::Tokens);
        assert_eq!(tokens("1", "1 2").message, "extra output: expected 1 tokens, found more (next: '2')");
        assert_eq!(tokens("1 2", "1").message, "output ended early: expected token 2 '2'");
        assert_eq!(
            ["", "7", "7 8 9"].map(|text| tokens(text, text).message),
            ["0 tokens match", "1 token match", "3 tokens match"]
        );
        let list = |count: usize| (0..count).map(|n| n.to_string()).collect::<Vec<_>>();
        let nth = |count: usize| {
            let wrong = [list(count - 1), vec!["x".into()]].concat().join(" ");
            tokens(&list(count).join(" "), &wrong).message.split(' ').next().unwrap().to_string()
        };
        assert_eq!(
            [1, 2, 3, 4, 11, 12, 13, 21, 22, 23, 101, 111, 112].map(nth),
            ["1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "22nd", "23rd", "101st", "111th", "112th"]
        );
    }

    #[test]
    fn case_is_ignored_only_when_asked_to() {
        assert!(with(Checker::TokensCi)("YES\nNo", "yes\nNO").ok);
        assert!(with(Checker::TokensCi)("ДА ΟΔΟΣ", "да οδος").ok);
        assert!(!with(Checker::TokensCi)("yes", "yeş").ok);
        assert!(!with(Checker::Tokens)("YES", "yes").ok);
    }

    #[test]
    fn numbers_may_be_off_by_the_tolerance_absolute_or_relative() {
        let float = with(Checker::Float);
        for (expected, actual, ok) in [
            ("0.3333333", "0.33333335", true),
            ("1000000.0", "1000000.5", true),
            ("1.0", "1.00001", false),
            ("2 abc", "2.0000001 abc", true),
            ("abc", "abd", false),
            ("0", "0.000001", true),
            ("0", "0.0000011", false),
            ("1000000", "1000001", true),
            ("1000000", "1000001.5", false),
            ("1", "1.0000005", true),
            (".5", "+5.e-1", true),
            ("1e5", "100000", true),
            ("inf nan", "inf nan", true),
            ("nan", "NaN", false),
            ("inf", "1e999", false),
            ("1e999", "1e998", true),
            ("0x10", "16", false),
            ("1e", "1", false),
            (".", "0", false),
        ] {
            assert_eq!(float(expected, actual).ok, ok, "{expected} and {actual}");
        }
        let message = "2nd number differs: expected 2.5, found 2.6 (error 0.1 > 0.000001)";
        assert_eq!(float("1 2.5", "1 2.6").message, message);
        let message = "1st number differs: expected 1e999, found 1 (error Infinity > 0.000001)";
        assert_eq!(float("1e999", "1").message, message);
    }

    #[test]
    fn lines_ignore_only_what_is_at_their_end() {
        let by_line = with(Checker::Lines);
        assert!(by_line("a b\nc\n", "a b  \nc\n\n").ok);
        assert!(by_line("", "\n \n").ok);
        let message = "line 1 differs (whitespace differs): expected 'a b', found 'a  b'";
        assert_eq!(by_line("a b\nc\n", "a  b\nc\n").message, message);
        let wrong = by_line("a\nb\nc\n", "a\nx\nc\n");
        assert_eq!(wrong, Comparison::differs("line 2 differs: expected 'b', found 'x'".into(), Some(1), Some(1)));
        let missing = by_line("a\nb\n", "a\n");
        assert_eq!(missing, Comparison::differs("expected 2 lines, found 1".into(), Some(1), Some(1)));
        assert_eq!(
            [by_line("a\n", "a"), by_line("a\nb", "a\nb\n")].map(|found| found.message),
            ["1 line match", "2 lines match"]
        );
    }

    #[test]
    fn exact_forgives_only_windows_newlines() {
        let exact = with(Checker::Exact);
        assert_eq!(exact("a\nb\n", "a\r\nb\r\n").message, "outputs are identical");
        assert!(!exact("a\nb\n", "a\nb").ok);
        assert!(!exact("a \n", "a\n").ok);
        let message = "line 1 differs (whitespace differs): expected 'a ', found 'a'";
        assert_eq!(exact("a \nb", "a\nb").message, message);
    }

    #[test]
    fn long_texts_are_cut_to_60_characters_in_messages() {
        let tokens = with(Checker::Tokens);
        let [fits, long] = ["a".repeat(60), "a".repeat(61)];
        assert_eq!(tokens(&fits, "b").message, format!("1st token differs: expected '{fits}', found 'b'"));
        assert_eq!(tokens(&long, "b").message, format!("1st token differs: expected '{}…', found 'b'", "a".repeat(59)));
    }

    proptest! {
        #[test]
        fn anything_matches_itself_with_any_checker(text in "[a-c0-9.\r\n\t é]{0,60}") {
            for checker in [Checker::Tokens, Checker::TokensCi, Checker::Float, Checker::Lines, Checker::Exact] {
                prop_assert!(compare(checker, 1e-6, &text, &text).ok);
                prop_assert!(compare(checker, 1e-6, &text, &unix_newlines(&text)).ok);
            }
        }

        #[test]
        fn tokens_match_exactly_when_the_words_do(a in "[ab \r\n]{0,12}", b in "[ab \r\n]{0,12}") {
            let words = |text: &str| text.split_whitespace().map(String::from).collect::<Vec<_>>();
            prop_assert_eq!(compare(Checker::Tokens, 0.0, &a, &b).ok, words(&a) == words(&b));
        }

        #[test]
        fn the_line_of_a_wrong_token_is_where_it_is(before in "[a \r\n]{0,20}") {
            let line = unix_newlines(&before).matches('\n').count();
            let found = compare(Checker::Tokens, 0.0, &format!("{before} x"), &format!("{before} y"));
            prop_assert_eq!(places(&found), (Some(line), Some(line)));
        }

        #[test]
        fn a_number_is_read_exactly_when_it_has_the_shape_of_one(token in "[+-]?[0-9.eE+-]{0,6}") {
            let shape = |text: &str| {
                let text = text.strip_prefix(['+', '-']).unwrap_or(text);
                let (mantissa, exponent) = text.split_once(['e', 'E']).map_or((text, None), |(m, e)| (m, Some(e)));
                let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
                let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
                let parts = [whole, fraction].iter().all(|part| part.is_empty() || digits(part));
                parts && !(whole.is_empty() && fraction.is_empty()) && exponent.is_none_or(|e| digits(e.strip_prefix(['+', '-']).unwrap_or(e)))
            };
            prop_assert_eq!(as_number(&token).is_some(), shape(&token));
        }
    }
}
