use std::collections::BTreeMap;

use browser::Text;
use common::limits::LIMITS;
use problem::{CaseId, Preview, Side};

pub(crate) const TYPED_UNITS: usize = 100;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum LastEdit {
    Typing,
    Reset,
    Paste { before: Text, after: Text },
}

impl LastEdit {
    pub(crate) fn of(before: &Text, after: &Text) -> Self {
        if after.units() > before.units() + TYPED_UNITS {
            Self::Paste { before: before.clone(), after: after.clone() }
        } else {
            Self::Typing
        }
    }
}

pub(crate) type Edits = BTreeMap<(CaseId, Side), LastEdit>;

pub(crate) fn insert(text: &Text, (from, to): (usize, usize), inserted: &Text) -> Text {
    let (before, after) = (text.first_units(from), text.after_units(to));
    let room = (LIMITS.case_chars as usize).saturating_sub(before.units() + after.units());
    before.join(&inserted.unix_newlines().first_units(room)).join(&after)
}

pub(crate) fn is_drawn_whole(text: &Text, last: Option<&LastEdit>) -> bool {
    last == Some(&LastEdit::Typing) || !Preview::is_needed_for(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_goes_in_place_of_what_is_selected_with_the_newlines_of_unix() {
        let inserted = insert(&"1 2\n3".into(), (2, 4), &"a\r\nb\rc".into());
        assert_eq!(inserted, "1 a\nb\nc3".into());
    }

    #[test]
    fn a_case_keeps_no_more_than_it_can_hold() {
        let most = LIMITS.case_chars as usize;
        let almost = Text::from(&*"x".repeat(most - 2));
        let full = insert(&almost, (1, 2), &"abcdef".into());
        assert_eq!((full.units(), full.first_units(5)), (most, "xabcx".into()));
    }

    #[test]
    fn adding_much_at_once_is_a_paste() {
        let text = |count: usize| Text::from(&*"x".repeat(count));
        assert_eq!(LastEdit::of(&text(5), &text(105)), LastEdit::Typing);
        assert_eq!(LastEdit::of(&text(5), &text(106)), LastEdit::Paste { before: text(5), after: text(106) });
        assert_eq!(LastEdit::of(&text(500), &text(0)), LastEdit::Typing);
    }

    #[test]
    fn a_long_text_is_drawn_whole_only_while_it_is_typed_in() {
        let long = Text::from(&*"1\n".repeat(3000));
        assert!(is_drawn_whole(&"1\n".into(), None));
        assert!(is_drawn_whole(&long, Some(&LastEdit::Typing)));
        for last in [None, Some(LastEdit::Reset), Some(LastEdit::of(&"".into(), &long))] {
            assert!(!is_drawn_whole(&long, last.as_ref()));
        }
    }
}
