use browser::Text;
use judge::{Checker, Settings};
use serde::{Deserialize, Serialize};
use source::Standard;

use crate::{Files, Problem, TestCase};

#[derive(Serialize, Deserialize)]
struct Head {
    name: String,
    std: Standard,
    time_limit_ms: u32,
    memory_limit_mb: u32,
    checker: Checker,
    eps_bits: u64,
    are_checked: Vec<bool>,
    files: Vec<String>,
}

pub fn keep(problem: &Problem) -> Vec<Text> {
    let Problem { name, std, settings, source, tests, files } = problem;
    let head = Head {
        name: name.clone(),
        std: *std,
        time_limit_ms: settings.time_limit_ms,
        memory_limit_mb: settings.memory_limit_mb,
        checker: settings.checker,
        eps_bits: settings.eps.to_bits(),
        are_checked: tests.iter().map(|test| test.expected.is_some()).collect(),
        files: files.names().map(Into::into).collect(),
    };
    let head = Text::from(&*serde_json::to_string(&head).unwrap_or_default());
    let cases = tests.iter().flat_map(|test| [Some(&test.input), test.expected.as_ref()].into_iter().flatten());
    let texts = [source].into_iter().chain(cases).chain(files.iter().map(|(_, text)| text));
    [head].into_iter().chain(texts.cloned()).collect()
}

pub fn take_back(kept: &[Text]) -> Option<Problem> {
    let mut rest = kept.iter().cloned();
    let head: Head = serde_json::from_str(&rest.next()?.read()).ok()?;
    let source = rest.next()?;
    let mut case =
        |is_checked: bool| Some(TestCase::new(rest.next()?, if is_checked { Some(rest.next()?) } else { None }));
    let tests = head.are_checked.iter().map(|&is_checked| case(is_checked)).collect::<Option<_>>()?;
    let mut files = Files::default();
    for name in &head.files {
        files.set(name, &rest.next()?);
    }
    let settings = Settings {
        time_limit_ms: head.time_limit_ms,
        memory_limit_mb: head.memory_limit_mb,
        checker: head.checker,
        eps: f64::from_bits(head.eps_bits),
    };
    rest.next().is_none().then_some(Problem { name: head.name, std: head.std, settings, source, tests, files })
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    prop_compose! {
        fn problems()(
            name in ".{0,8}",
            std in prop::sample::select(Standard::ALL.to_vec()),
            checker in prop::sample::select(Checker::ALL.to_vec()),
            eps in 0.0..1.0_f64,
            source in ".{0,8}",
            tests in prop::collection::vec((".{0,8}", prop::option::of(".{0,8}")), 0..4),
            files in prop::collection::btree_map("[a-z]{1,4}", ".{0,8}", 0..4),
        ) -> Problem {
            let text = |text: String| Text::from(&*text);
            let mut problem = Problem::new(text(source));
            problem.name = name;
            problem.std = std;
            problem.settings = Settings { checker, eps, ..problem.settings };
            problem.tests = tests.into_iter().map(|(input, expected)| TestCase::new(text(input), expected.map(text))).collect();
            for (name, contents) in files {
                problem.files.set(&name, &text(contents));
            }
            problem
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

        #[test]
        fn a_problem_that_was_kept_comes_back_as_it_was(problem in problems(), extra in ".{0,8}") {
            let kept = keep(&problem);
            let mut back = take_back(&kept).unwrap();
            for (test, before) in back.tests.iter_mut().zip(&problem.tests) {
                test.id = before.id;
            }
            prop_assert_eq!(&back, &problem);
            prop_assert_eq!(take_back(&kept[1..]), None);
            prop_assert_eq!(take_back(&[kept, vec![Text::from(&*extra)]].concat()), None);
        }
    }
}
