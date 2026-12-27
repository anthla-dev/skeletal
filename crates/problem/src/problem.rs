use browser::Text;
use common::files::SOURCE;
use common::limits::LIMITS;
use common::text::is_space;
use judge::{DEFAULT_SETTINGS, Settings};
use source::{Code, Standard};

use crate::{CaseId, Files, Side, Tab, TestCase};

pub const DEFAULT_STANDARD: Standard = Standard::Cpp23;

#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    pub name: String,
    pub std: Standard,
    pub settings: Settings,
    pub source: Text,
    pub tests: Vec<TestCase>,
    pub files: Files,
}

impl Problem {
    pub fn new(source: Text) -> Self {
        Self {
            name: String::new(),
            std: DEFAULT_STANDARD,
            settings: DEFAULT_SETTINGS,
            source,
            tests: vec![TestCase::empty()],
            files: Files::default(),
        }
    }

    pub fn has_code(&self, starting_code: &Text) -> bool {
        self.source != *starting_code || !self.files.is_empty()
    }

    pub fn has_details(&self) -> bool {
        !self.name.chars().all(is_space) || !self.tests.iter().all(TestCase::is_empty)
    }

    pub fn is_new(&self, starting_code: &Text) -> bool {
        !self.has_code(starting_code) && !self.has_details()
    }

    pub fn case(&self, id: CaseId) -> Option<&TestCase> {
        self.tests.iter().find(|test| test.id == id)
    }

    pub fn add_case(&mut self) -> Option<CaseId> {
        if self.tests.len() >= LIMITS.max_cases as usize {
            return None;
        }
        let test = TestCase::empty();
        let id = test.id;
        self.tests.push(test);
        Some(id)
    }

    pub fn remove_case(&mut self, id: CaseId) {
        self.tests.retain(|test| test.id != id);
    }

    pub fn has(&self, tab: &Tab) -> bool {
        match tab {
            Tab::Source => true,
            Tab::File(name) => self.files.has(name),
            Tab::Case(id, _) => self.case(*id).is_some(),
        }
    }

    pub fn text(&self, tab: &Tab) -> Option<Text> {
        match tab {
            Tab::Source => Some(self.source.clone()),
            Tab::File(name) => self.files.get(name).cloned(),
            Tab::Case(id, side) => self.case(*id).map(|test| test.text(*side)),
        }
    }

    pub fn set_text(&mut self, tab: &Tab, text: &Text) {
        match tab {
            Tab::Source => self.source = text.first_units(LIMITS.file_chars as usize),
            Tab::File(name) => self.files.set(name, text),
            Tab::Case(id, side) => self.set_case_text(*id, *side, text),
        }
    }

    pub fn set_case_text(&mut self, id: CaseId, side: Side, text: &Text) {
        if let Some(test) = self.tests.iter_mut().find(|test| test.id == id) {
            test.set_text(side, text);
        }
    }

    pub fn code(&self) -> Code {
        Code::read(self.std, self.source.read(), |name| self.files.get(name).map(Text::read))
    }

    pub fn code_of(&self, helper: &str) -> Option<Code> {
        let source = self.files.get(helper)?.read();
        let text_of = |name: &str| if name == SOURCE { Some(&self.source) } else { self.files.get(name) };
        Some(Code::read(self.std, source, |name| text_of(name).map(Text::read)))
    }

    pub fn sources(&self) -> Vec<String> {
        [SOURCE].into_iter().chain(self.files.names()).map(Into::into).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use judge::Checker;

    const START: &str = "int main() {}\n";

    fn fresh() -> Problem {
        Problem::new(START.into())
    }

    fn with_file(name: &str, text: &str) -> Problem {
        let mut problem = fresh();
        problem.files.set(name, &text.into());
        problem
    }

    #[test]
    fn a_new_problem_has_one_empty_case_and_the_default_settings() {
        let problem = fresh();
        let start = Text::from(START);
        assert_eq!((problem.tests.len(), problem.settings), (1, DEFAULT_SETTINGS));
        assert!(problem.is_new(&start));
        assert!(Problem { name: " ".into(), ..fresh() }.is_new(&start));
        assert!(!Problem { name: "A".into(), ..fresh() }.is_new(&start));
        assert!(!with_file("in1", "").is_new(&start));
        assert!(!problem.is_new(&"int main() { }\n".into()));
    }

    #[test]
    fn cases_are_added_changed_and_removed_up_to_the_limit() {
        let mut problem = fresh();
        let first = problem.tests[0].id;
        let second = problem.add_case().unwrap();
        problem.set_case_text(second, Side::Input, &"5\n".into());
        assert_ne!(first, second);
        assert_eq!(problem.case(second).unwrap().input, "5\n".into());
        assert_eq!(problem.case(first).unwrap().input, "".into());
        problem.remove_case(second);
        assert_eq!(problem.case(second), None);
        let added = (0..30).filter_map(|_| problem.add_case()).count();
        assert_eq!((added, problem.tests.len()), (19, LIMITS.max_cases as usize));
    }

    #[test]
    fn the_text_of_a_case_ends_at_the_limit_whoever_writes_it() {
        let long = Text::from(&*"x".repeat(LIMITS.case_chars as usize + 3));
        let mut problem = fresh();
        let id = problem.tests[0].id;
        problem.set_text(&Tab::Case(id, Side::Input), &long);
        problem.set_case_text(id, Side::Expected, &long);
        let lengths = [Side::Input, Side::Expected].map(|side| problem.tests[0].text(side).units());
        assert_eq!(lengths, [LIMITS.case_chars as usize; 2]);
    }

    #[test]
    fn a_tab_reads_and_writes_the_code_a_file_or_a_case() {
        let mut problem = with_file("in1", "1\n");
        problem.tests = vec![TestCase::new("".into(), None)];
        let id = problem.tests[0].id;
        let tabs =
            [Tab::named("main.cpp"), Tab::named("in1"), Tab::Case(id, Side::Input), Tab::Case(id, Side::Expected)];
        let texts = |problem: &Problem| tabs.each_ref().map(|tab| problem.text(tab).unwrap().read());
        assert_eq!(texts(&problem), [START, "1\n", "", ""]);
        for (number, tab) in tabs.iter().enumerate() {
            problem.set_text(tab, &Text::from(&*format!("new {number}")));
        }
        assert_eq!(texts(&problem), ["new 0", "new 1", "new 2", "new 3"]);
        let gone = Tab::Case(TestCase::empty().id, Side::Input);
        assert_eq!([problem.text(&gone), problem.text(&Tab::named("in2"))], [None, None]);
        let before = problem.clone();
        problem.set_text(&gone, &"late".into());
        assert_eq!(problem, before);
    }

    #[test]
    fn code_comes_with_what_it_includes_and_a_helper_may_include_the_solution() {
        let mut problem = with_file("lib.h", "int f();\n");
        problem.source = "#include \"lib.h\"\n".into();
        problem.files.set("checker.cpp", &"#include \"main.cpp\"\n".into());
        problem.files.set("in1", &"1".into());
        assert_eq!(problem.code().files.keys().collect::<Vec<_>>(), ["lib.h"]);
        let checker = problem.code_of("checker.cpp").unwrap();
        assert_eq!(checker.files.keys().collect::<Vec<_>>(), ["lib.h", "main.cpp"]);
        assert_eq!(problem.code_of("interactor.cpp"), None);
        assert_eq!(problem.sources(), ["main.cpp", "lib.h", "checker.cpp", "in1"]);
    }

    #[test]
    fn settings_can_be_told_from_the_default_ones() {
        let changed = Settings { checker: Checker::Exact, ..DEFAULT_SETTINGS };
        assert_ne!(Problem { settings: changed, ..fresh() }.settings, DEFAULT_SETTINGS);
    }
}
