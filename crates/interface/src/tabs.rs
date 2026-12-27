use judge::Checker;
use problem::{Problem, Side, Tab};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Tabs {
    pub(crate) open: Vec<Tab>,
    pub(crate) active: Tab,
}

impl Default for Tabs {
    fn default() -> Self {
        Self { open: Vec::new(), active: Tab::Source }
    }
}

impl Tabs {
    pub(crate) fn visible(&self, problem: &Problem, shows_every_file: bool) -> Self {
        let mut open: Vec<_> = self.open.iter().filter(|tab| problem.has(tab)).cloned().collect();
        if shows_every_file {
            let files = problem.files.names().map(|name| Tab::File(name.into()));
            let more: Vec<_> = files.filter(|tab| !open.contains(tab)).collect();
            open.extend(more);
        }
        let active = if open.contains(&self.active) { self.active.clone() } else { Tab::Source };
        Self { open, active }
    }

    pub(crate) fn show(&mut self, tab: Tab) {
        if tab != Tab::Source && !self.open.contains(&tab) {
            self.open.push(tab.clone());
        }
        self.active = tab;
    }

    pub(crate) fn close(&mut self, tab: &Tab) {
        let Some(at) = self.open.iter().position(|open| open == tab) else { return };
        self.open.remove(at);
        if self.active == *tab {
            let beside = self.open.get(at.saturating_sub(1));
            self.active = beside.cloned().unwrap_or(Tab::Source);
        }
    }

    pub(crate) fn rename(&mut self, from: &str, to: &str) {
        for tab in self.open.iter_mut().chain([&mut self.active]) {
            if matches!(tab, Tab::File(name) if name == from) {
                *tab = Tab::File(to.into());
            }
        }
    }
}

pub(crate) fn title(problem: &Problem, tab: &Tab) -> String {
    let Tab::Case(id, side) = tab else { return tab.to_string() };
    let number = problem.tests.iter().take_while(|test| test.id != *id).count() + 1;
    let is_judged_by_a_program = matches!(problem.settings.checker, Checker::Interactive | Checker::Custom);
    let what = match side {
        Side::Input => "input",
        Side::Expected if is_judged_by_a_program => "answer",
        Side::Expected => "expected output",
    };
    format!("Case {number} {what}")
}

#[cfg(test)]
mod tests {
    use browser::Text;

    use super::*;

    fn file(name: &str) -> Tab {
        Tab::File(name.into())
    }

    fn tabs(open: &[&str], active: &str) -> Tabs {
        Tabs { open: open.iter().map(|name| file(name)).collect(), active: Tab::named(active) }
    }

    fn problem(files: &[&str]) -> Problem {
        let mut problem = Problem::new(Text::default());
        for name in files {
            problem.files.set(name, &Text::default());
        }
        problem
    }

    #[test]
    fn a_file_opens_once() {
        let mut open = Tabs::default();
        for name in ["in1", "in2", "in1"] {
            open.show(file(name));
        }
        assert_eq!(open, tabs(&["in1", "in2"], "in1"));
        open.show(Tab::Source);
        assert_eq!(open, tabs(&["in1", "in2"], "main.cpp"));
    }

    #[test]
    fn the_tab_to_the_left_shows_when_the_one_that_shows_is_closed() {
        for (open, active, closed, left, then) in [
            (&["in1", "in2", "in3"][..], "in2", "in2", &["in1", "in3"][..], "in1"),
            (&["in1", "in2"], "in1", "in1", &["in2"], "in2"),
            (&["in1"], "in1", "in1", &[], "main.cpp"),
            (&["in1", "in2", "in3"], "in2", "in3", &["in1", "in2"], "in2"),
            (&["in1"], "in1", "gone", &["in1"], "in1"),
        ] {
            let mut shown = tabs(open, active);
            shown.close(&file(closed));
            assert_eq!(shown, tabs(left, then), "{closed} of {open:?}");
        }
    }

    #[test]
    fn a_tab_goes_with_its_file() {
        let shown = tabs(&["in1", "out1", "toString"], "out1").visible(&problem(&["in1"]), false);
        assert_eq!(shown, tabs(&["in1"], "main.cpp"));
    }

    #[test]
    fn every_file_can_have_a_tab_after_the_ones_that_are_open() {
        let (problem, open) = (problem(&["in1", "in2", "out1"]), tabs(&["in2"], "in2"));
        assert_eq!(open.visible(&problem, false), open);
        assert_eq!(open.visible(&problem, true), tabs(&["in2", "in1", "out1"], "in2"));
    }

    #[test]
    fn a_renamed_tab_stays_where_it_is() {
        let mut open = tabs(&["in1", "in2"], "in1");
        open.rename("in1", "big");
        assert_eq!(open, tabs(&["big", "in2"], "big"));
    }

    #[test]
    fn a_tab_of_a_case_is_named_after_the_place_of_the_case_and_goes_with_it() {
        let mut problem = problem(&["in1"]);
        let first = problem.tests[0].id;
        let second = problem.add_case().unwrap();
        let expected = Tab::Case(first, Side::Expected);
        let open = [expected.clone(), file("in1"), Tab::Case(second, Side::Input)];
        let titles = open.each_ref().map(|tab| title(&problem, tab));
        assert_eq!(titles, ["Case 1 expected output", "in1", "Case 2 input"]);
        for checker in [Checker::Interactive, Checker::Custom] {
            problem.settings.checker = checker;
            assert_eq!(title(&problem, &expected), "Case 1 answer");
        }
        problem.remove_case(first);
        let shown = Tabs { active: expected, open: open.into() }.visible(&problem, false);
        assert_eq!(shown, Tabs { open: vec![file("in1"), Tab::Case(second, Side::Input)], active: Tab::Source });
        assert_eq!(title(&problem, &Tab::Case(second, Side::Input)), "Case 1 input");
    }
}
