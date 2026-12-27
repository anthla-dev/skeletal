use std::ops::ControlFlow;

use browser::Text;
use common::limits::LIMITS;
use common::text::clip;

const SHOWN_LINES: usize = 8;
const SHOWN_UNITS: usize = 200;
const DRAWN_COLUMNS: usize = 10_000;
const MOST_BYTES_OF_A_UNIT: usize = 3;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Preview {
    pub head: Vec<String>,
    pub lines: usize,
}

#[derive(Default)]
struct Reader {
    head: Vec<Vec<u8>>,
    newlines: usize,
    ends_in_newline: bool,
}

impl Reader {
    fn take(&mut self, piece: &[u8]) {
        let mut rest = piece;
        while self.newlines < SHOWN_LINES && !rest.is_empty() {
            let end = rest.iter().position(|&byte| byte == b'\n').unwrap_or(rest.len());
            if self.head.len() == self.newlines {
                self.head.push(Vec::new());
            }
            if let Some(line) = self.head.last_mut() {
                let room = ((SHOWN_UNITS + 1) * MOST_BYTES_OF_A_UNIT).saturating_sub(line.len());
                line.extend(rest.iter().take(end.min(room)));
            }
            self.newlines += usize::from(end < rest.len());
            rest = rest.get(end + 1..).unwrap_or_default();
        }
        self.newlines += bytecount::count(rest, b'\n');
        self.ends_in_newline = piece.last() == Some(&b'\n');
    }
}

impl Preview {
    pub fn of(text: &Text) -> Self {
        let mut reader = Reader { ends_in_newline: true, ..Reader::default() };
        text.read_in_pieces(|piece| {
            reader.take(piece);
            ControlFlow::Continue(())
        });
        let shown = |line: Vec<u8>| clip(&String::from_utf8_lossy(&line), SHOWN_UNITS).into_owned();
        Self {
            head: reader.head.into_iter().map(shown).collect(),
            lines: reader.newlines + usize::from(!reader.ends_in_newline),
        }
    }

    pub fn is_needed_for(text: &Text) -> bool {
        let most = LIMITS.box_lines as usize + 1;
        text.units() > LIMITS.box_chars as usize || lines_up_to(text, most + 1) > most
    }
}

pub fn lines_up_to(text: &Text, most: usize) -> usize {
    let mut found = 1;
    text.read_in_pieces(|piece| {
        found += bytecount::count(piece, b'\n');
        if found < most { ControlFlow::Continue(()) } else { ControlFlow::Break(()) }
    });
    found.min(most)
}

pub fn has_undrawn_text(text: &Text) -> bool {
    let (mut start, end) = (0, text.units());
    while start + DRAWN_COLUMNS < end {
        match text.last_newline(start + DRAWN_COLUMNS) {
            Some(newline) if newline >= start => start = newline + 1,
            _ => return true,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::text::units;
    use proptest::prelude::*;

    fn text(text: &str) -> Text {
        Text::from(text)
    }

    fn preview(of: &str) -> Preview {
        Preview::of(&text(of))
    }

    #[test]
    fn a_text_box_holds_what_is_neither_long_nor_has_many_lines() {
        let (chars, lines) = (LIMITS.box_chars as usize, LIMITS.box_lines as usize);
        let is_needed = |of: &str| Preview::is_needed_for(&text(of));
        assert!(!is_needed(""));
        assert!(!is_needed(&"x".repeat(chars)));
        assert!(is_needed(&"x".repeat(chars + 1)));
        assert!(!is_needed(&"\n".repeat(lines)));
        assert!(is_needed(&"\n".repeat(lines + 1)));
    }

    #[test]
    fn a_preview_shows_the_start_of_the_first_lines_and_counts_them_all() {
        assert_eq!(preview(""), Preview::default());
        assert_eq!(preview("1 2\n\n3"), Preview { head: vec!["1 2".into(), String::new(), "3".into()], lines: 3 });
        assert_eq!(preview("a\n"), Preview { head: vec!["a".into()], lines: 1 });
        let long = preview(&format!("{}\n{}", "é".repeat(201), "7\n".repeat(20)));
        assert_eq!((long.head.len(), long.lines), (SHOWN_LINES, 21));
        assert_eq!(long.head[0], format!("{}…", "é".repeat(199)));
    }

    #[test]
    fn a_line_that_the_editor_would_not_draw_whole_is_found() {
        let line = "x".repeat(DRAWN_COLUMNS);
        assert!(!has_undrawn_text(&text(&line)));
        assert!(!has_undrawn_text(&text(&format!("{line}\n{line}\n1"))));
        assert!(has_undrawn_text(&text(&format!("{line}y"))));
        assert!(has_undrawn_text(&text(&format!("1\n{line}\n{line}y\n1"))));
    }

    proptest! {
        #[test]
        fn a_preview_is_what_the_lines_of_the_text_say(of in "([ab é😀]{0,3}\n){0,12}[a😀]{0,250}") {
            let mut lines: Vec<_> = of.split('\n').collect();
            if lines.last() == Some(&"") {
                lines.pop();
            }
            let head: Vec<_> = lines.iter().take(SHOWN_LINES).map(|line| clip(line, SHOWN_UNITS).into_owned()).collect();
            prop_assert!(head.iter().all(|line| units(line) <= SHOWN_UNITS));
            prop_assert_eq!(preview(&of), Preview { head, lines: lines.len() });
        }
    }
}
