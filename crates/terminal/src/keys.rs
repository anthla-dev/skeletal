#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Key {
    Text(String),
    Enter,
    Tab,
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    WordLeft,
    WordRight,
    Up,
    Down,
    EraseBefore,
    EraseAfter,
    EraseWord,
    EndOfInput,
    Interrupt,
    ClearScreen,
    Unknown,
}

const ESCAPE: char = '\x1b';
const BELL: char = '\x07';
const STRING_END: &str = "\x1b\\";

fn is_control(c: char) -> bool {
    c < ' ' || c == '\x7f'
}

fn named(sequence: &str) -> Key {
    match sequence {
        "\r" | "\n" => Key::Enter,
        "\t" => Key::Tab,
        "\x7f" | "\x08" => Key::Backspace,
        "\x1b[3~" => Key::Delete,
        "\x1b[D" | "\x02" => Key::Left,
        "\x1b[C" | "\x06" => Key::Right,
        "\x1b[H" | "\x1bOH" | "\x1b[1~" | "\x01" => Key::Home,
        "\x1b[F" | "\x1bOF" | "\x1b[4~" | "\x05" => Key::End,
        "\x1b[1;5D" | "\x1bb" => Key::WordLeft,
        "\x1b[1;5C" | "\x1bf" => Key::WordRight,
        "\x1b[A" => Key::Up,
        "\x1b[B" => Key::Down,
        "\x15" => Key::EraseBefore,
        "\x0b" => Key::EraseAfter,
        "\x17" => Key::EraseWord,
        "\x04" => Key::EndOfInput,
        "\x03" => Key::Interrupt,
        "\x0c" => Key::ClearScreen,
        _ => Key::Unknown,
    }
}

fn reply_length(after_escape: &str) -> usize {
    let bell = after_escape.find(BELL).map(|at| at + BELL.len_utf8());
    let end = after_escape.find(STRING_END).map(|at| at + STRING_END.len());
    bell.into_iter().chain(end).min().unwrap_or(after_escape.len())
}

fn length(data: &str) -> usize {
    let Some(after_escape) = data.strip_prefix(ESCAPE) else {
        let text = data.find(is_control).unwrap_or(data.len());
        return if text > 0 { text } else { 1 };
    };
    let chars = |count: usize| after_escape.char_indices().nth(count).map_or(after_escape.len(), |(at, _)| at);
    let rest = match after_escape.chars().next() {
        Some(']' | 'P' | '_' | '^' | 'X') => reply_length(after_escape),
        Some('[') => {
            let last = after_escape.char_indices().skip(1).find(|(_, c)| ('@'..='~').contains(c));
            last.map_or(after_escape.len(), |(at, _)| at + 1)
        }
        Some('O') => chars(2),
        _ => chars(1),
    };
    ESCAPE.len_utf8() + rest
}

#[derive(Debug, Clone)]
pub(crate) struct Keys<'a>(pub(crate) &'a str);

impl Iterator for Keys<'_> {
    type Item = Key;

    fn next(&mut self) -> Option<Key> {
        let (key, rest) = self.0.split_at_checked(length(self.0)).filter(|(key, _)| !key.is_empty())?;
        self.0 = rest;
        Some(if key.starts_with(is_control) { named(key) } else { Key::Text(key.into()) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn keys(data: &str) -> Vec<Key> {
        Keys(data).collect()
    }

    fn text(text: &str) -> Key {
        Key::Text(text.into())
    }

    #[test]
    fn typed_or_pasted_text_stays_together_and_control_keys_come_one_at_a_time() {
        assert_eq!(keys("echo a\recho é\r"), [text("echo a"), Key::Enter, text("echo é"), Key::Enter]);
        assert_eq!(keys("ab\x7f\x08\t"), [text("ab"), Key::Backspace, Key::Backspace, Key::Tab]);
        assert_eq!(keys(""), []);
    }

    #[test]
    fn each_escape_sequence_is_one_key() {
        assert_eq!(keys("\x1b[[A"), [Key::Unknown, text("A")]);
        assert_eq!(
            keys("\x1b[A\x1b[1;5D\x1b[3~x\x1bOH\x1bb\x1b[99~\x1bé\x1b"),
            [
                Key::Up,
                Key::WordLeft,
                Key::Delete,
                text("x"),
                Key::Home,
                Key::WordLeft,
                Key::Unknown,
                Key::Unknown,
                Key::Unknown,
            ]
        );
    }

    #[test]
    fn what_the_terminal_answers_a_program_that_asked_for_a_colour_is_not_typed_text() {
        for reply in
            ["\x1b]10;rgb:cccc/cccc/cccc\x1b\\", "\x1b]4;1;rgb:cdcd/3131/3131\x07", "\x1bP1$r0m\x1b\\", "\x1b]4;1"]
        {
            assert_eq!(keys(&format!("ls{reply}")), [text("ls"), Key::Unknown]);
        }
        assert_eq!(keys("\x1b]11;rgb:1919/1a1a/1b1b\x1b\\ -a\r"), [Key::Unknown, text(" -a"), Key::Enter]);
    }

    proptest! {
        #[test]
        fn nothing_that_arrives_is_lost_or_read_twice(data in "(\\x1b|\\[|O|\\]|[a-zé0-9;~]|\\x07|\\\\|\r|\n){0,30}") {
            let mut rest = data.as_str();
            let mut steps = 0;
            while !rest.is_empty() {
                let (key, after) = rest.split_at(length(rest));
                prop_assert!(!key.is_empty());
                rest = after;
                steps += 1;
            }
            prop_assert_eq!(keys(&data).len(), steps);
        }
    }
}
