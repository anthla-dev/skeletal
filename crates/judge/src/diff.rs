use common::text::{clip, lines, trim_end};
use serde::{Deserialize, Serialize};

const AROUND: usize = 6;
const SHOWN: usize = 240;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DiffRow {
    pub expected_no: Option<usize>,
    pub expected: Option<String>,
    pub actual_no: Option<usize>,
    pub actual: Option<String>,
    pub differs: bool,
    pub anchor: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DiffWindow {
    pub rows: Vec<DiffRow>,
    pub expected_lines: usize,
    pub actual_lines: usize,
}

struct Side<'a> {
    around: Vec<Option<&'a str>>,
    count: usize,
}

fn side(text: &str, anchor: usize) -> Side<'_> {
    let mut around = vec![None; 2 * AROUND + 1];
    let mut count = 0;
    let mut last = "";
    for (at, line) in lines(text).enumerate() {
        if let Some(slot) = (at + AROUND).checked_sub(anchor).and_then(|slot| around.get_mut(slot)) {
            *slot = Some(line);
        }
        count = at + 1;
        last = line;
    }
    if last.is_empty() {
        count -= 1;
        if let Some(slot) = (count + AROUND).checked_sub(anchor).and_then(|slot| around.get_mut(slot)) {
            *slot = None;
        }
    }
    Side { around, count }
}

pub fn window(expected: &str, actual: &str, expected_line: Option<usize>, actual_line: Option<usize>) -> DiffWindow {
    let expected_anchor = expected_line.or(actual_line).unwrap_or(0);
    let actual_anchor = actual_line.unwrap_or(expected_anchor);
    let (wanted, printed) = (side(expected, expected_anchor), side(actual, actual_anchor));
    let number = |anchor: usize, slot: usize| (anchor + slot + 1).saturating_sub(AROUND);
    let shown = |line: Option<&str>| line.map(|line| clip(line, SHOWN).into_owned());
    let rows = wanted.around.iter().zip(&printed.around).enumerate().filter(|(_, sides)| *sides != (&None, &None));
    let rows = rows.map(|(slot, (&want, &got))| DiffRow {
        expected_no: want.map(|_| number(expected_anchor, slot)),
        expected: shown(want),
        actual_no: got.map(|_| number(actual_anchor, slot)),
        actual: shown(got),
        differs: want.map(trim_end) != got.map(trim_end),
        anchor: slot == AROUND,
    });
    DiffWindow { rows: rows.collect(), expected_lines: wanted.count, actual_lines: printed.count }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbered(count: usize) -> String {
        (1..=count).fold(String::new(), |text, line| format!("{text}line {line}\n"))
    }

    fn numbers(window: &DiffWindow) -> Vec<(Option<usize>, Option<usize>)> {
        window.rows.iter().map(|row| (row.expected_no, row.actual_no)).collect()
    }

    #[expect(clippy::unnecessary_wraps, reason = "it stands for a line that was found")]
    fn at(line: usize) -> Option<usize> {
        Some(line)
    }

    #[test]
    fn six_lines_either_side_of_the_mismatch_are_shown_and_numbered_from_1() {
        let text = numbered(40);
        let found = window(&text, &text.replace("line 20\n", "line twenty\n"), at(19), at(19));
        assert_eq!(numbers(&found), (14..=26).map(|line| (at(line), at(line))).collect::<Vec<_>>());
        let different: Vec<_> = found.rows.iter().filter(|row| row.differs).collect();
        assert_eq!(different.len(), 1);
        assert_eq!(
            (different[0].expected.as_deref(), different[0].actual.as_deref()),
            (Some("line 20"), Some("line twenty"))
        );
        assert_eq!(found.rows.iter().position(|row| row.anchor), at(6));
    }

    #[test]
    fn it_stops_at_the_first_and_last_lines() {
        let text = numbered(5);
        let top = window(&text, &text, at(0), at(0));
        assert_eq!(numbers(&top), (1..=5).map(|line| (at(line), at(line))).collect::<Vec<_>>());
        assert!(top.rows[0].anchor);
        let end = window(&text, &text, at(4), at(4));
        assert_eq!((end.rows.len(), end.rows[4].anchor), (5, true));
    }

    #[test]
    fn the_final_newline_is_not_a_line_and_windows_newlines_are_like_unix_ones() {
        let found = window("a\nb\n", "a\r\nb", at(1), at(1));
        assert_eq!((found.expected_lines, found.actual_lines), (2, 2));
        assert!(found.rows.iter().all(|row| !row.differs && row.expected == row.actual));
        assert_eq!(window("", "\n\n", None, None).actual_lines, 2);
    }

    #[test]
    fn a_line_on_one_side_only_differs() {
        let found = window("a\nb\nc\n", "a\nb\n", at(2), at(2));
        let missing = DiffRow {
            expected_no: at(3),
            expected: Some("c".into()),
            actual_no: None,
            actual: None,
            differs: true,
            anchor: true,
        };
        assert_eq!(found.rows.last(), Some(&missing));
        let extra = window("a\n", "a\nb\n", None, at(1));
        let last = extra.rows.last().unwrap();
        assert_eq!((last.expected_no, last.actual_no, last.anchor), (None, at(2), true));
        assert!(window("a\n\n", "a\n", None, None).rows[1].differs);
    }

    #[test]
    fn the_two_sides_line_up_at_the_mismatch() {
        let found = window("1\n2\n3\n4\n5\n", "1 2 3\n4\nx\n", at(4), at(2));
        assert_eq!(numbers(&found)[1..], [(at(2), None), (at(3), at(1)), (at(4), at(2)), (at(5), at(3))]);
        assert_eq!(found.rows.iter().position(|row| row.anchor), at(4));
        let start = window("a\n", "b\n", None, None);
        assert_eq!((numbers(&start), start.rows[0].anchor), (vec![(at(1), at(1))], true));
    }

    #[test]
    fn trailing_spaces_do_not_count_and_long_lines_are_cut() {
        assert!(!window("a  \n", "a\n", at(0), at(0)).rows[0].differs);
        let long = window(&"x".repeat(300), "y\n", at(0), at(0)).rows[0].expected.clone().unwrap();
        assert_eq!((long.chars().count(), long.ends_with('…')), (240, true));
    }
}
