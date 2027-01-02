use browser::Text;
use common::files::SOURCE;
use common::limits::LIMITS;
use common::text::trim;

const LONGEST_NAME: usize = 64;
const UNTITLED: &str = "Untitled-problem";

pub fn is_file_name(name: &str) -> bool {
    let is_plain = |byte: u8| byte.is_ascii_alphanumeric() || b"_.+-".contains(&byte);
    (1..=LONGEST_NAME).contains(&name.len()) && name.bytes().all(is_plain) && !matches!(name, "." | "..")
}

pub fn is_cpp(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, extension)| {
        ["cpp", "cc", "cxx", "c++"].iter().any(|known| extension.eq_ignore_ascii_case(known))
    })
}

pub(crate) fn download_base(problem_name: &str) -> String {
    let is_kept = |c: char| c.is_ascii_alphanumeric() || c == '-';
    let words: Vec<_> = trim(problem_name).split(|c| !is_kept(c)).filter(|word| !word.is_empty()).collect();
    let name: String = words.join("_").chars().take(LIMITS.download_name_chars as usize).collect();
    if name.is_empty() { UNTITLED.into() } else { name }
}

pub fn download_name(problem_name: &str) -> String {
    format!("{}.cpp", download_base(problem_name))
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Files(Vec<(String, Text)>);

impl Files {
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (&str, &Text)> + Clone {
        self.0.iter().map(|(name, text)| (name.as_str(), text))
    }

    pub fn names(&self) -> impl ExactSizeIterator<Item = &str> + Clone {
        self.iter().map(|(name, _)| name)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn get(&self, name: &str) -> Option<&Text> {
        self.iter().find_map(|(known, text)| (known == name).then_some(text))
    }

    pub fn has(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    pub fn room_for(&self, name: &str) -> usize {
        let others: usize = self.iter().filter(|(known, _)| *known != name).map(|(_, text)| text.units()).sum();
        (LIMITS.total_file_chars as usize).saturating_sub(others).min(LIMITS.file_chars as usize)
    }

    pub fn set(&mut self, name: &str, text: &Text) {
        let text = text.first_units(self.room_for(name));
        match self.0.iter_mut().find(|(known, _)| known == name) {
            Some((_, kept)) => *kept = text,
            None => self.0.push((name.into(), text)),
        }
    }

    pub fn remove(&mut self, name: &str) {
        self.0.retain(|(known, _)| known != name);
    }

    pub fn rename(&mut self, from: &str, to: &str) {
        let is_allowed = self.complaint(to, Some(from)).is_none();
        if let Some((name, _)) = self.0.iter_mut().find(|(known, _)| is_allowed && known == from) {
            to.clone_into(name);
        }
    }

    pub fn next_input_name(&self) -> String {
        let names = (1..=self.len() + 1).map(|number| format!("in{number}"));
        names.into_iter().find(|name| !self.has(name)).unwrap_or_default()
    }

    pub fn complaint(&self, name: &str, current: Option<&str>) -> Option<String> {
        if name.is_empty() {
            Some("Type a name".into())
        } else if current == Some(name) {
            None
        } else if name == SOURCE {
            Some(format!("{SOURCE} is the solution"))
        } else if !is_file_name(name) {
            Some("Use letters, digits, dots, dashes and underscores".into())
        } else if self.has(name) {
            Some(format!("{name} already exists"))
        } else if current.is_none() && self.len() >= LIMITS.max_files as usize {
            Some(format!("A problem can have at most {} files", LIMITS.max_files))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Side, Tab, TestCase};
    use common::limits::MB;
    use proptest::prelude::*;

    fn text(units: u32) -> Text {
        Text::from(&*"x".repeat(units as usize))
    }

    fn files(names: &[&str]) -> Files {
        let mut files = Files::default();
        for name in names {
            files.set(name, &Text::from(*name));
        }
        files
    }

    #[test]
    fn a_file_has_only_the_room_that_the_others_leave() {
        let files = Files(vec![("a".into(), text(30 * MB)), ("b".into(), text(1))]);
        assert_eq!(files.room_for("b"), 2 * MB as usize);
        assert_eq!(files.room_for("a"), LIMITS.file_chars as usize);
        assert_eq!(Files::default().room_for("new"), LIMITS.file_chars as usize);
    }

    #[test]
    fn a_text_that_is_too_long_loses_its_end() {
        let mut files = Files::default();
        files.set("in1", &text(LIMITS.file_chars + 3));
        assert_eq!(files.get("in1").map(Text::units), Some(LIMITS.file_chars as usize));
    }

    #[test]
    fn files_keep_their_order_also_when_one_is_written_or_renamed() {
        let mut files = files(&["b", "a", "c"]);
        files.set("b", &text(1));
        files.rename("a", "z");
        assert_eq!(files.names().collect::<Vec<_>>(), ["b", "z", "c"]);
        files.remove("b");
        assert_eq!(files.names().collect::<Vec<_>>(), ["z", "c"]);
        assert_eq!(files.get("z"), Some(&Text::from("a")));
    }

    #[test]
    fn a_name_that_is_not_allowed_or_taken_renames_nothing() {
        let mut files = files(&["a", "b"]);
        for (from, to) in [("a", "main.cpp"), ("a", "b"), ("a", ""), ("missing", "other")] {
            files.rename(from, to);
        }
        assert_eq!(files.names().collect::<Vec<_>>(), ["a", "b"]);
    }

    #[test]
    fn a_name_that_does_not_work_says_why() {
        let mut files = files(&["in1", "toString"]);
        let said = |name: &str, files: &Files| files.complaint(name, None);
        assert_eq!(said("", &files).as_deref(), Some("Type a name"));
        assert_eq!(said("main.cpp", &files).as_deref(), Some("main.cpp is the solution"));
        assert_eq!(said("a/b", &files).as_deref(), Some("Use letters, digits, dots, dashes and underscores"));
        assert_eq!(said("in1", &files).as_deref(), Some("in1 already exists"));
        assert_eq!(said("constructor", &files), None);
        for number in files.len()..LIMITS.max_files as usize {
            files.set(&format!("f{number}"), &text(0));
        }
        assert_eq!(said("one-more", &files).as_deref(), Some("A problem can have at most 50 files"));
        assert_eq!(files.complaint("other", Some("in1")), None);
    }

    #[test]
    fn the_next_input_is_the_first_number_that_is_free() {
        assert_eq!(files(&["in1", "in3"]).next_input_name(), "in2");
        assert_eq!(Files::default().next_input_name(), common::files::FIRST_INPUT);
    }

    #[test]
    fn a_file_with_cpp_code_is_known_by_its_ending() {
        assert!(["a.cpp", "b.CC", "c.cxx", "d.c++"].into_iter().all(is_cpp));
        assert!(!["cpp", "a.h", "a.cpp.txt", "in1"].into_iter().any(is_cpp));
    }

    #[test]
    fn a_download_is_named_after_the_problem() {
        let names = ["B. Two Arrays", "  ", "", "!!!", "_a_ (b)-", "Ünï"].map(download_name);
        let untitled = "Untitled-problem.cpp";
        assert_eq!(names, ["B_Two_Arrays.cpp", untitled, untitled, untitled, "a_b_-.cpp", "n.cpp"]);
        assert_eq!(download_name(&"x".repeat(300)).len(), LIMITS.download_name_chars as usize + ".cpp".len());
    }

    proptest! {
        #[test]
        fn only_short_plain_names_are_file_names(name in "([a-c_.+-]|[ /\\\\é😀\n\u{0}<]){0,70}") {
            let is_plain = name.chars().all(|c| "abc_.+-".contains(c));
            let expected = is_plain && !name.is_empty() && name.len() <= 64 && name != "." && name != "..";
            prop_assert_eq!(is_file_name(&name), expected);
        }
    }

    #[test]
    fn no_file_can_have_the_name_of_a_case() {
        let case = TestCase::empty().id;
        assert!([Side::Input, Side::Expected].iter().all(|side| !is_file_name(&Tab::Case(case, *side).to_string())));
    }
}
