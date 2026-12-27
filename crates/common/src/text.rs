use std::borrow::Cow;

use crate::limits::{KB, MB};
use crate::number::{show, show_one_decimal};

const BYTE_ORDER_MARK: char = '\u{FEFF}';

pub fn is_space(c: char) -> bool {
    c == BYTE_ORDER_MARK || (c.is_whitespace() && c != '\u{85}')
}

pub fn is_blank(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t'..=b'\r')
}

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn trim_end(text: &str) -> &str {
    text.trim_end_matches(is_space)
}

pub fn trim(text: &str) -> &str {
    text.trim_matches(is_space)
}

pub fn units(text: &str) -> usize {
    if text.is_ascii() { text.len() } else { text.chars().map(char::len_utf16).sum() }
}

pub fn first_units(text: &str, most: usize) -> &str {
    if text.len() <= most {
        return text;
    }
    if let Some(start) = text.get(..most).filter(|start| start.is_ascii()) {
        return start;
    }
    let mut used = 0;
    let end = text.char_indices().find(|&(_, c)| {
        used += c.len_utf16();
        used > most
    });
    end.and_then(|(at, _)| text.get(..at)).unwrap_or(text)
}

pub fn last_units(text: &str, most: usize) -> &str {
    if text.len() <= most {
        return text;
    }
    let mut used = 0;
    let start = text.char_indices().rev().take_while(|&(_, c)| {
        used += c.len_utf16();
        used <= most
    });
    start.last().and_then(|(at, _)| text.get(at..)).unwrap_or_default()
}

pub fn clip(text: &str, most: usize) -> Cow<'_, str> {
    if text.len() <= most || units(text) <= most {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(format!("{}…", first_units(text, most.saturating_sub(1))))
    }
}

pub fn unix_newlines(text: &str) -> Cow<'_, str> {
    if text.contains('\r') { Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n")) } else { Cow::Borrowed(text) }
}

pub fn output(bytes: &[u8]) -> Cow<'_, str> {
    String::from_utf8_lossy(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes))
}

#[derive(Debug, Clone)]
pub struct Lines<'a> {
    rest: Option<&'a str>,
}

pub fn lines(text: &str) -> Lines<'_> {
    Lines { rest: Some(text) }
}

impl<'a> Iterator for Lines<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let rest = self.rest?;
        let Some((line, after)) =
            rest.bytes().position(|b| b == b'\n' || b == b'\r').and_then(|at| rest.split_at_checked(at))
        else {
            self.rest = None;
            return Some(rest);
        };
        self.rest = after.strip_prefix("\r\n").or_else(|| after.get(1..));
        Some(line)
    }
}

pub fn without_colors(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("\x1b[") {
        plain.push_str(before);
        let code = after.trim_start_matches(|c: char| c.is_ascii_digit() || c == ';');
        if let Some(next) = code.strip_prefix(['K', 'm']) {
            rest = next;
        } else {
            plain.push_str("\x1b[");
            rest = after;
        }
    }
    plain.push_str(rest);
    plain
}

pub fn bytes(count: f64) -> String {
    let rounded = |n: f64| show(show_one_decimal(n).parse().unwrap_or(n));
    if count >= f64::from(MB) {
        format!("{} MB", rounded(count / f64::from(MB)))
    } else if count >= f64::from(KB) {
        format!("{} KB", rounded(count / f64::from(KB)))
    } else {
        format!("{} bytes", show(count))
    }
}

pub fn plural(count: usize, word: &str) -> String {
    format!("{count} {word}{}", if count == 1 { "" } else { "s" })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn spaces_are_the_ones_that_javascript_trims() {
        assert_eq!(trim("\u{FEFF}\u{A0} a\u{85} \u{2028}\u{3000}\n"), "a\u{85}");
        assert_eq!(trim_end(" a\u{FEFF}\t"), " a");
    }

    #[test]
    fn the_end_of_a_long_text_is_cut_the_same_way() {
        assert_eq!([0, 1, 2, 3, 4, 9].map(|most| last_units("aé😀b", most)), ["", "b", "b", "😀b", "é😀b", "aé😀b"]);
    }

    #[test]
    fn long_texts_are_cut_in_utf_16_units_but_never_inside_a_letter() {
        assert_eq!(clip("abc", 3), "abc");
        assert_eq!(clip("abcd", 3), "ab…");
        assert_eq!(clip("éééé", 4), "éééé");
        assert_eq!(clip("😀😀", 4), "😀😀");
        assert_eq!(clip("😀😀😀", 4), "😀…");
        assert_eq!(first_units("a😀b", 2), "a");
        assert_eq!(first_units("a😀b", 3), "a😀");
        assert_eq!(units("a😀é"), 4);
    }

    #[test]
    fn lines_end_in_any_of_the_three_ways() {
        assert_eq!(lines("a\nb\r\nc\rd").collect::<Vec<_>>(), ["a", "b", "c", "d"]);
        assert_eq!(lines("").collect::<Vec<_>>(), [""]);
        assert_eq!(lines("a\r\n\n").collect::<Vec<_>>(), ["a", "", ""]);
        assert_eq!(lines("\r\r\n").collect::<Vec<_>>(), ["", "", ""]);
    }

    #[test]
    fn only_colors_are_taken_out() {
        assert_eq!(without_colors("\x1b[01;31m\x1b[Kerror\x1b[m\x1b[K \x1b[2J\x1b[A"), "error \x1b[2J\x1b[A");
        assert_eq!(without_colors("\x1b[\x1b[1m"), "\x1b[");
    }

    #[test]
    fn sizes_have_one_decimal_at_most() {
        let sizes = [1023.0, 1024.0, 1536.0, 1_048_575.0, 1_572_864.0, 67_108_864.0];
        assert_eq!(sizes.map(bytes), ["1023 bytes", "1 KB", "1.5 KB", "1024 KB", "1.5 MB", "64 MB"]);
    }

    #[test]
    fn output_loses_a_byte_order_mark_and_shows_bytes_that_are_not_text() {
        assert_eq!(output(b"\xEF\xBB\xBFa"), "a");
        assert_eq!(output(b"a\xFFb\xF0\x9F\x98"), "a\u{FFFD}b\u{FFFD}");
    }

    proptest! {
        #[test]
        fn lines_are_those_of_the_text_with_unix_newlines(text in "[a\r\n é]{0,40}") {
            let normal = unix_newlines(&text);
            prop_assert_eq!(lines(&text).collect::<Vec<_>>(), normal.split('\n').collect::<Vec<_>>());
        }

        #[test]
        fn a_clipped_text_fits(text in ".{0,40}", most in 1..30usize) {
            let clipped = clip(&text, most);
            prop_assert!(units(&clipped) <= most);
        }
    }
}
