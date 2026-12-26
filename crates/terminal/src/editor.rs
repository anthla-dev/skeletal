use std::collections::VecDeque;
use std::fmt::Write;

use common::limits::{KB, LIMITS, MB};
use common::number::show_one_decimal;
use common::text::{bytes, is_space, trim, trim_end, units};

use crate::keys::Key;
use crate::style::{PROMPT, PROMPT_CELLS, dim};

const HINT: &str = "type help to see the commands";
const HISTORY_MOST: usize = 200;
const HISTORY_LONGEST: usize = 4096;

#[derive(Debug, Default)]
struct Line {
    before: String,
    after: String,
}

impl Line {
    fn text(&self) -> String {
        [self.before.as_str(), self.after.as_str()].concat()
    }

    fn sizes(&self) -> (usize, usize) {
        (self.before.len(), self.after.len())
    }

    fn move_left(&mut self, to: usize) {
        let passed = self.before.split_off(to);
        self.after.insert_str(0, &passed);
    }

    fn move_right(&mut self, by: usize) {
        self.before.extend(self.after.drain(..by));
    }

    fn word_start(&self) -> usize {
        let words = trim_end(&self.before);
        words.len() - words.rsplit(is_space).next().map_or(0, str::len)
    }

    fn word_end(&self) -> usize {
        let word = self.after.trim_start_matches(is_space);
        let spaces = self.after.len() - word.len();
        word.find(is_space).map_or(self.after.len(), |length| spaces + length)
    }
}

#[derive(Debug, Clone, Default)]
struct History {
    lines: VecDeque<String>,
    at: usize,
    draft: String,
}

impl History {
    fn remember(&mut self, line: &str) {
        if trim(line).is_empty() || units(line) > HISTORY_LONGEST || self.lines.back().is_some_and(|last| last == line)
        {
            return;
        }
        self.lines.push_back(line.into());
        if self.lines.len() > HISTORY_MOST {
            self.lines.pop_front();
        }
    }

    fn older(&mut self, line: &Line) -> Option<String> {
        let at = self.at.checked_sub(1)?;
        if self.at == self.lines.len() {
            self.draft = line.text();
        }
        self.at = at;
        self.lines.get(at).cloned()
    }

    fn newer(&mut self) -> Option<String> {
        if self.at >= self.lines.len() {
            return None;
        }
        self.at += 1;
        Some(self.lines.get(self.at).unwrap_or(&self.draft).clone())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Pressed {
    Edited,
    Submitted(String),
    Interrupted,
    AskedToClear,
    AskedToComplete,
}

#[derive(Debug, Default)]
pub(crate) struct Editor {
    line: Line,
    history: History,
    drawn: usize,
    is_stale: bool,
    left_out: Option<usize>,
}

impl Editor {
    pub(crate) fn text(&self) -> String {
        self.line.text()
    }

    pub(crate) fn before_cursor(&self) -> &str {
        &self.line.before
    }

    pub(crate) fn remembered(&self) -> usize {
        self.history.lines.len()
    }

    pub(crate) fn remember(&mut self, line: &str) {
        self.history.remember(line);
    }

    pub(crate) fn open(&mut self, columns: usize) -> String {
        self.line = Line::default();
        self.history.at = self.history.lines.len();
        self.redraw(columns)
    }

    pub(crate) fn replace(&mut self, text: String) {
        self.line = Line { before: text, after: String::new() };
        self.is_stale = true;
    }

    pub(crate) fn insert(&mut self, text: &str) {
        self.line.before.push_str(text);
        self.is_stale = true;
    }

    pub(crate) fn press(&mut self, key: Key) -> Pressed {
        let sizes = self.line.sizes();
        let pressed = self.apply(key);
        self.is_stale |= self.line.sizes() != sizes;
        pressed
    }

    fn apply(&mut self, key: Key) -> Pressed {
        let line = &mut self.line;
        match key {
            Key::Text(text) => {
                let size = units(&text);
                if units(&line.before) + units(&line.after) + size > LIMITS.command_chars as usize {
                    self.left_out = Some(size);
                    return Pressed::Edited;
                }
                line.before.push_str(&text);
            }
            Key::Backspace => drop(line.before.pop()),
            Key::Delete | Key::EndOfInput => drop(line.after.drain(..first_letter(&line.after))),
            Key::Left => line.move_left(line.before.len() - last_letter(&line.before)),
            Key::Right => line.move_right(first_letter(&line.after)),
            Key::Home => line.move_left(0),
            Key::End => line.move_right(line.after.len()),
            Key::WordLeft => line.move_left(line.word_start()),
            Key::WordRight => line.move_right(line.word_end()),
            Key::EraseBefore => line.before.clear(),
            Key::EraseAfter => line.after.clear(),
            Key::EraseWord => line.before.truncate(line.word_start()),
            Key::Up => {
                if let Some(older) = self.history.older(line) {
                    self.replace(older);
                }
            }
            Key::Down => {
                if let Some(newer) = self.history.newer() {
                    self.replace(newer);
                }
            }
            Key::Enter => return Pressed::Submitted(line.text()),
            Key::Interrupt => return Pressed::Interrupted,
            Key::ClearScreen => return Pressed::AskedToClear,
            Key::Tab => return Pressed::AskedToComplete,
            Key::Unknown => {}
        }
        Pressed::Edited
    }

    pub(crate) fn settle(&mut self, columns: usize) -> Option<String> {
        if let Some(size) = self.left_out.take() {
            let size = if size < MB as usize {
                format!("{} KB", size.div_ceil(KB as usize))
            } else {
                #[expect(clippy::cast_precision_loss)]
                let mb = size as f64 / f64::from(MB);
                format!("{} MB", show_one_decimal(mb))
            };
            let most = bytes(LIMITS.command_chars.into());
            let note = dim(&format!(
                "[that paste is {size}, too long for a command ({most} at most), so it was left out; for a big input, paste it into a file tab, then run ./main < in1]"
            ));
            return Some(format!("{}\n{note}\n{}", self.draw(columns), self.redraw(columns)));
        }
        self.is_stale.then(|| self.draw(columns))
    }

    pub(crate) fn leave(&mut self, columns: usize) -> String {
        let cursor = self.line.before.len();
        self.line.move_right(self.line.after.len());
        let drawn = self.draw(columns);
        self.line.move_left(cursor);
        drawn
    }

    pub(crate) fn redraw(&mut self, columns: usize) -> String {
        self.drawn = 0;
        self.draw(columns)
    }

    fn draw(&mut self, columns: usize) -> String {
        self.is_stale = false;
        let columns = columns.max(1);
        let mut drawn = String::new();
        let up = |rows: usize| if rows > 0 { format!("\x1b[{rows}A") } else { String::new() };
        drawn += &up(self.drawn / columns);
        let Line { before, after } = &self.line;
        let _ = write!(drawn, "\r\x1b[J{PROMPT}{before}{after}");
        let is_first = before.is_empty() && after.is_empty() && self.history.lines.is_empty();
        if is_first && PROMPT_CELLS + HINT.len() < columns {
            let _ = write!(drawn, "{}\r\x1b[{PROMPT_CELLS}C", dim(HINT));
            self.drawn = PROMPT_CELLS;
            return drawn;
        }
        let cursor = PROMPT_CELLS + units(before);
        let end = cursor + units(after);
        if end.is_multiple_of(columns) {
            drawn.push('\n');
        }
        drawn += &up(end / columns - cursor / columns);
        drawn.push('\r');
        if !cursor.is_multiple_of(columns) {
            let _ = write!(drawn, "\x1b[{}C", cursor % columns);
        }
        self.drawn = cursor;
        drawn
    }
}

fn first_letter(text: &str) -> usize {
    text.chars().next().map_or(0, char::len_utf8)
}

fn last_letter(text: &str) -> usize {
    text.chars().next_back().map_or(0, char::len_utf8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Keys;
    use proptest::prelude::*;

    fn typed(editor: &mut Editor, keys: &str) -> (String, String) {
        for key in Keys(keys) {
            assert_eq!(editor.press(key), Pressed::Edited);
        }
        (editor.line.before.clone(), editor.line.after.clone())
    }

    #[test]
    fn letters_and_words_are_passed_and_erased_whole() {
        let mut editor = Editor::default();
        let mut after = |keys: &str| {
            let (before, after) = typed(&mut editor, keys);
            format!("{before}|{after}")
        };
        assert_eq!(after("one  twö 😀"), "one  twö 😀|");
        assert_eq!(after("\x1b[D"), "one  twö |😀");
        assert_eq!(after("\x1bb"), "one  |twö 😀");
        assert_eq!(after("\x1bf"), "one  twö| 😀");
        assert_eq!(after("\x7f\x1b[C\x1b[3~"), "one  tw |");
        assert_eq!(after("\x17"), "one  |");
        assert_eq!(after("\x1bb\x1bb"), "|one  ");
        assert_eq!(after("\x1b[1;5C"), "one|  ");
        assert_eq!(after("\x1b[1;5C"), "one  |");
        assert_eq!(after("\x01\x0b"), "|");
    }

    #[test]
    fn a_line_longer_than_the_terminal_is_wide_is_drawn_over_the_rows_it_took() {
        let mut editor = Editor::default();
        editor.remember("x");
        editor.open(10);
        typed(&mut editor, "1234567890");
        assert_eq!(editor.settle(10).unwrap(), format!("\r\x1b[J{PROMPT}1234567890\r\x1b[2C"));
        typed(&mut editor, "\x1b[H");
        assert_eq!(editor.settle(10).unwrap(), format!("\x1b[1A\r\x1b[J{PROMPT}1234567890\x1b[1A\r\x1b[2C"));
        typed(&mut editor, "\x05\x7f\x7f");
        assert_eq!(editor.settle(10).unwrap(), format!("\r\x1b[J{PROMPT}12345678\n\r"));
        assert_eq!(editor.settle(10), None);
    }

    #[test]
    fn keys_that_change_nothing_draw_nothing() {
        let mut editor = Editor::default();
        assert_eq!(editor.open(80), format!("\r\x1b[J{PROMPT}{}\r\x1b[2C", dim(HINT)));
        for keys in ["\x7f", "\x1b[D", "\x1b[A", "\x1b[B", "\x05", "\x1b[5~"] {
            typed(&mut editor, keys);
            assert_eq!(editor.settle(80), None);
        }
    }

    #[test]
    fn another_line_of_the_same_length_is_drawn() {
        let mut editor = Editor::default();
        editor.remember("ls");
        editor.remember("cd");
        editor.open(80);
        for (key, line) in [("\x1b[A", "cd"), ("\x1b[A", "ls"), ("\x1b[B", "cd")] {
            typed(&mut editor, key);
            assert!(editor.settle(80).unwrap().contains(line));
        }
    }

    #[test]
    fn the_hint_is_left_out_where_it_would_wrap() {
        let mut editor = Editor::default();
        assert_eq!(editor.open(PROMPT_CELLS + HINT.len()), format!("\r\x1b[J{PROMPT}\r\x1b[2C"));
        assert!(editor.open(PROMPT_CELLS + HINT.len() + 1).contains(HINT));
    }

    proptest! {
        #[test]
        fn any_keys_keep_a_line_within_its_limit(keys in "(\\x1b\\[[ABCDHF]|\\x1b[bf]|[a-zé😀 ]|[\\x01\\x05\\x04\\x0b\\x15\\x17\\x7f]){0,60}", columns in 0..12usize) {
            let mut editor = Editor::default();
            editor.open(columns);
            for key in Keys(&keys) {
                editor.press(key);
                editor.settle(columns);
            }
            prop_assert_eq!(editor.drawn, PROMPT_CELLS + units(&editor.line.before));
        }
    }
}
