use common::text::is_space;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Cursor<'a>(pub(crate) &'a str);

pub(crate) fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn is_same_letter(a: char, b: char) -> bool {
    if a.is_ascii() || b.is_ascii() { a.eq_ignore_ascii_case(&b) } else { a.to_lowercase().eq(b.to_lowercase()) }
}

impl<'a> Cursor<'a> {
    pub(crate) fn step(self) -> Option<(char, Self)> {
        let mut chars = self.0.chars();
        chars.next().map(|c| (c, Self(chars.as_str())))
    }

    pub(crate) fn one(self, wanted: &[char]) -> Option<Self> {
        self.step().and_then(|(c, rest)| wanted.contains(&c).then_some(rest))
    }

    pub(crate) fn maybe(self, wanted: char) -> Self {
        self.one(&[wanted]).unwrap_or(self)
    }

    pub(crate) fn take(self, test: impl Fn(char) -> bool) -> (&'a str, Self) {
        let end = self.0.find(|c| !test(c)).unwrap_or(self.0.len());
        let (taken, rest) = self.0.split_at_checked(end).unwrap_or((self.0, ""));
        (taken, Self(rest))
    }

    pub(crate) fn some(self, test: impl Fn(char) -> bool) -> Option<(&'a str, Self)> {
        Some(self.take(test)).filter(|(taken, _)| !taken.is_empty())
    }

    pub(crate) fn space(self) -> Self {
        self.take(is_space).1
    }

    pub(crate) fn words(self, any_of: &[&str]) -> Option<Self> {
        any_of.iter().find_map(|words| {
            words
                .chars()
                .try_fold(self, |at, wanted| at.step().and_then(|(c, rest)| is_same_letter(c, wanted).then_some(rest)))
        })
    }

    pub(crate) fn number(self) -> Option<(f64, Self)> {
        let digits = |at: Self| at.some(|c| c.is_ascii_digit());
        let (whole, rest) = digits(self)?;
        match rest.one(&['.', ',']).and_then(digits) {
            Some((fraction, rest)) => Some((format!("{whole}.{fraction}").parse().ok()?, rest)),
            None => Some((whole.parse().ok()?, rest)),
        }
    }

    pub(crate) fn find<T>(self, parse: impl Fn(Self) -> Option<T>) -> Option<(Self, T)> {
        let mut at = self;
        loop {
            if let Some(found) = parse(at) {
                return Some((at, found));
            }
            at = at.step()?.1;
        }
    }

    pub(crate) fn within<T>(self, most: usize, parse: impl Fn(Self) -> Option<T>) -> Option<T> {
        let mut at = self;
        for _ in 0..most {
            if let Some(found) = parse(at) {
                return Some(found);
            }
            at = at.step()?.1;
        }
        parse(at)
    }

    pub(crate) fn is_at_end(self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_match_in_any_letter_case_and_numbers_take_either_point() {
        assert_eq!(Cursor("TIME Limit: 2").words(&["no", "time limit"]).unwrap().0, ": 2");
        assert_eq!(Cursor("Входные ДАННЫЕ").words(&["входные данные"]).unwrap().0, "");
        assert!(Cursor("tim").words(&["time"]).is_none());
        let number = |text| Cursor(text).number().map(|(number, rest)| (number, rest.0));
        assert_eq!(number("2,5 s"), Some((2.5, " s")));
        assert_eq!(number("10.x"), Some((10.0, ".x")));
        assert_eq!(number(".5"), None);
    }

    #[test]
    fn the_nearest_match_within_reach_is_found() {
        let digit = |at: Cursor| at.step().filter(|(c, _)| c.is_ascii_digit()).map(|(c, _)| c);
        assert_eq!(Cursor("ab12").find(digit).map(|(at, c)| (at.0.len(), c)), Some((2, '1')));
        assert_eq!([1, 2, 3].map(|most| Cursor("éb1").within(most, digit)), [None, Some('1'), Some('1')]);
    }
}
