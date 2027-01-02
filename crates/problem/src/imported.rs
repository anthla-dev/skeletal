use browser::Text;
use common::files::INTERACTOR;
use common::limits::LIMITS;
use common::number::show;
use common::text::first_units;
use judge::{Checker, Settings};
use statement::{Sample, Statement};

use crate::{Problem, TestCase};

#[derive(Debug, Clone, PartialEq)]
pub struct Imported {
    pub problem: Problem,
    pub notes: Vec<String>,
}

fn seconds(ms: u32) -> String {
    format!("{} s", show(f64::from(ms) / 1000.0))
}

pub fn import(statement: &Statement, base: Problem) -> Imported {
    let Statement { name, checker, eps, io_files, samples, .. } = statement;
    let (given_time, given_memory) = (statement.time_limit_ms, statement.memory_limit_mb);
    let settings = Settings {
        time_limit_ms: given_time
            .map_or(base.settings.time_limit_ms, |ms| ms.clamp(LIMITS.min_time_ms, LIMITS.max_time_ms)),
        memory_limit_mb: given_memory
            .map_or(base.settings.memory_limit_mb, |mb| mb.clamp(LIMITS.min_memory_mb, LIMITS.max_memory_mb)),
        checker: checker.unwrap_or(base.settings.checker),
        eps: eps.unwrap_or(base.settings.eps),
    };
    let (time, memory) = (settings.time_limit_ms, settings.memory_limit_mb);
    let room = LIMITS.case_chars as usize;
    let text = |text: &str| Text::from(first_units(text, room));
    let kept = samples.get(..LIMITS.max_cases as usize).unwrap_or(samples);
    let is_cut = |text: &str| first_units(text, room).len() < text.len();
    let notes = [
        given_time.filter(|&given| given != time).map(|given| {
            let [there, here, least, most] = [given, time, LIMITS.min_time_ms, LIMITS.max_time_ms].map(seconds);
            format!("The time limit is {there} there and {here} here, because Skeletal allows {least} to {most}.")
        }),
        given_memory.filter(|&given| given != memory).map(|given| {
            let (least, most) = (LIMITS.min_memory_mb, LIMITS.max_memory_mb);
            format!(
                "The memory limit is {given} MB there and {memory} MB here, because Skeletal allows {least} to {most} MB."
            )
        }),
        (!io_files.is_empty()).then(|| {
            let names = io_files.join(" and ");
            format!("There, programs use {names}. Here they read standard input and write standard output.")
        }),
        (*checker == Some(Checker::Interactive) && !base.files.has(INTERACTOR)).then(|| {
            format!(
                "It is interactive, so Run needs your own {INTERACTOR}. Settings can make one to start from, below Compare output."
            )
        }),
        samples.is_empty().then(|| "It has no samples, so there is one empty case.".into()),
        (samples.len() > kept.len())
            .then(|| format!("Only the first {} of its {} samples fit.", kept.len(), samples.len())),
        kept.iter()
            .any(|Sample { input, expected }| is_cut(input) || is_cut(expected))
            .then(|| "A sample was too long, so its end is missing.".into()),
    ];
    let case = |sample: &Sample| TestCase::new(text(&sample.input), Some(text(&sample.expected)));
    let problem = Problem {
        name: first_units(name, LIMITS.name_chars as usize).into(),
        settings,
        tests: if kept.is_empty() { base.tests } else { kept.iter().map(case).collect() },
        ..base
    };
    Imported { problem, notes: notes.into_iter().flatten().collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use source::Standard;

    const COPIED: &str = "C. Test\ntime limit per test\n2 seconds\nmemory limit per test\n256 megabytes\ninput\nstandard input\noutput\nstandard output\nExample\nInput\n1\nOutput\n2\n";
    const WITH_FILES: &str = "A. Files\ntime limit per test\n1 second\nmemory limit per test\n256 megabytes\ninput\ninput.txt\noutput\noutput.txt\nCopy data.txt twice.\n";

    fn statement() -> Statement {
        statement::read(COPIED).unwrap()
    }

    fn base() -> Problem {
        Problem { std: Standard::Cpp20, ..Problem::new("int main() {}\n".into()) }
    }

    fn texts(problem: &Problem) -> Vec<(String, String)> {
        let text = |test: &TestCase| (test.input.read(), test.expected.as_ref().unwrap().read());
        problem.tests.iter().map(text).collect()
    }

    #[test]
    fn a_statement_gives_what_it_says_and_the_rest_stays() {
        let given = Statement { checker: Some(Checker::Float), eps: Some(1e-4), ..statement() };
        let Imported { problem, notes } = import(&given, base());
        let settings = Settings { time_limit_ms: 2000, memory_limit_mb: 256, checker: Checker::Float, eps: 1e-4 };
        assert_eq!(texts(&problem), [("1".into(), "2".into())]);
        assert_eq!(problem, Problem { name: "C. Test".into(), settings, tests: problem.tests.clone(), ..base() });
        assert_eq!(notes, Vec::<String>::new());
        let says_no_limits = Statement { time_limit_ms: None, memory_limit_mb: None, ..statement() };
        assert_eq!(import(&says_no_limits, base()).problem.settings, base().settings);
    }

    #[test]
    fn a_statement_is_held_to_the_same_limits_as_typing_and_what_changed_is_said() {
        let sample = Sample { input: "y".repeat(LIMITS.case_chars as usize + 1), expected: String::new() };
        let Imported { problem, notes } = import(
            &Statement {
                name: "x".repeat(LIMITS.name_chars as usize + 5),
                time_limit_ms: Some(15_000),
                memory_limit_mb: Some(2048),
                samples: vec![sample; 25],
                ..statement()
            },
            base(),
        );
        assert_eq!((problem.settings.time_limit_ms, problem.settings.memory_limit_mb), (10_000, 1024));
        let sizes = (problem.name.len(), problem.tests.len(), problem.tests[0].input.units());
        assert_eq!(sizes, (200, LIMITS.max_cases as usize, LIMITS.case_chars as usize));
        let expected = [
            "The time limit is 15 s there and 10 s here, because Skeletal allows 0.1 s to 10 s.",
            "The memory limit is 2048 MB there and 1024 MB here, because Skeletal allows 16 to 1024 MB.",
            "Only the first 20 of its 25 samples fit.",
            "A sample was too long, so its end is missing.",
        ];
        assert_eq!(notes, expected);
    }

    #[test]
    fn what_works_differently_here_is_said() {
        let with_files = import(&statement::read(WITH_FILES).unwrap(), base());
        let expected = [
            "There, programs use input.txt and output.txt. Here they read standard input and write standard output.",
            "It has no samples, so there is one empty case.",
        ];
        assert_eq!(with_files.notes, expected);
        assert_eq!(texts(&with_files.problem), [(String::new(), String::new())]);
        let interactive = Statement { checker: Some(Checker::Interactive), ..statement() };
        assert_eq!(
            import(&interactive, base()).notes,
            [
                "It is interactive, so Run needs your own interactor.cpp. Settings can make one to start from, below Compare output."
            ]
        );
        let mut with_interactor = base();
        with_interactor.files.set(INTERACTOR, &"".into());
        assert_eq!(import(&interactive, with_interactor).notes, Vec::<String>::new());
    }
}
