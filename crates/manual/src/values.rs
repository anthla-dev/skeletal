use common::REPOSITORY;
use common::files::{CHECKER, CHECKER_EXAMPLE, INTERACTOR, INTERACTOR_EXAMPLE, SOURCE};
use common::limits::{KB, LIMITS, MB};
use common::number::show;
use explorer::{CORE_SLOWDOWN, GCC, HOST, on_codeforces};
use judge::{Checker, DEFAULT_SETTINGS, Verdict};
use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::Error;
use source::Standard;
use terminal::DEFAULT_COMMAND;

use crate::html::escape;

pub(crate) struct Values<'a> {
    pub(crate) clang_version: &'a str,
}

fn named<'a, T: Deserialize<'a>>(name: &'a str) -> Option<T> {
    T::deserialize(IntoDeserializer::<Error>::into_deserializer(name)).ok()
}

fn count(number: u32) -> String {
    if number < 1000 { number.to_string() } else { format!("{},{:03}", count(number / 1000), number % 1000) }
}

fn size(bytes: u32) -> String {
    let (unit, name) = if bytes < MB { (KB, "KB") } else { (MB, "MB") };
    format!("{} {name}", show(f64::from(bytes) / f64::from(unit)))
}

fn badge(code: &str) -> Option<String> {
    let label = named::<Verdict>(code)?.label();
    Some(format!(r#"<span class="docs-verdict tone-{}">{label}</span>"#, code.to_lowercase()))
}

impl Values<'_> {
    pub(crate) fn value(&self, name: &str) -> Result<String, String> {
        let known = match name {
            "source" => SOURCE.into(),
            "checker" => CHECKER.into(),
            "checker_example" => CHECKER_EXAMPLE.into(),
            "interactor" => INTERACTOR.into(),
            "interactor_example" => INTERACTOR_EXAMPLE.into(),
            "compile_command" => DEFAULT_COMMAND.replace('\n', " "),
            "repository" => REPOSITORY.into(),
            "clang" => format!("Clang {}", self.clang_version.split('.').next().unwrap_or_default()),
            "gcc" => GCC.version.into(),
            "gcc_cpp20" => on_codeforces(Standard::Cpp20).version.into(),
            "gcc_cpp23" => on_codeforces(Standard::Cpp23).version.into(),
            "explorer_host" => HOST.into(),
            "core_slowdown" => CORE_SLOWDOWN.to_string(),
            "time_allowance" => LIMITS.time_allowance.to_string(),
            "grace_ms" => LIMITS.grace_ms.to_string(),
            "run_minutes" => show(f64::from(LIMITS.run_budget_ms) / 60_000.0),
            "min_time" => count(LIMITS.min_time_ms),
            "max_time" => count(LIMITS.max_time_ms),
            "start_time" => count(DEFAULT_SETTINGS.time_limit_ms),
            "min_memory" => count(LIMITS.min_memory_mb),
            "max_memory" => count(LIMITS.max_memory_mb),
            "start_memory" => count(DEFAULT_SETTINGS.memory_limit_mb),
            "max_stack" => count(LIMITS.max_stack_mb),
            "tolerance" => format!("{:.6}", DEFAULT_SETTINGS.eps),
            "max_cases" => count(LIMITS.max_cases),
            "case_size" => size(LIMITS.case_chars),
            "box_lines" => count(LIMITS.box_lines),
            "box_size" => size(LIMITS.box_chars),
            "max_files" => count(LIMITS.max_files),
            "file_size" => size(LIMITS.file_chars),
            "files_size" => size(LIMITS.total_file_chars),
            "problem_file_size" => size(LIMITS.problem_file_bytes),
            "output_size" => size(LIMITS.output_bytes),
            "shown_output_size" => size(LIMITS.shown_stdout_chars),
            _ => {
                let label = named(name).map(Verdict::label).or_else(|| named(name).map(Checker::label));
                label.ok_or_else(|| format!("nothing is known as {{{name}}}"))?.into()
            }
        };
        Ok(known)
    }

    fn markup(&self, name: &str) -> Result<String, String> {
        match name.strip_prefix("verdict ").and_then(badge) {
            Some(badge) => Ok(badge),
            None => Ok(escape(&self.value(name)?)),
        }
    }

    pub(crate) fn fill(&self, text: &str) -> Result<String, String> {
        let mut filled = String::new();
        let mut rest = text;
        while let Some((before, from)) = rest.split_once('{') {
            let (name, after) = from.split_once('}').ok_or_else(|| format!("a brace stays open in: {text}"))?;
            filled += &escape(before);
            filled += &self.markup(name)?;
            rest = after;
        }
        Ok(filled + &escape(rest))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(text: &str) -> String {
        Values { clang_version: "22.0.0-git1" }.fill(text).unwrap()
    }

    #[test]
    fn numbers_and_sizes_read_as_on_the_page() {
        assert_eq!([count(7), count(999), count(1000), count(1_234_005)], ["7", "999", "1,000", "1,234,005"]);
        assert_eq!([256 * KB, MB, 5 * MB / 2].map(size), ["256 KB", "1 MB", "2.5 MB"]);
        assert_eq!(filled("{tolerance}, {clang}"), "0.000001, Clang 22");
    }

    #[test]
    fn verdicts_and_checkers_go_by_the_names_they_have_in_the_code() {
        assert_eq!(
            filled("{WA} or {tokens}"),
            format!("{} or {}", Verdict::WrongAnswer.label(), Checker::Tokens.label())
        );
        let badge = r#"<span class="docs-verdict tone-wa">Wrong answer</span>"#;
        assert_eq!(filled("a < {verdict WA}"), format!("a &lt; {badge}"));
    }

    #[test]
    fn an_unknown_name_is_an_error() {
        let fill = |text| Values { clang_version: "" }.fill(text).unwrap_err();
        assert_eq!(fill("up to {many} cases"), "nothing is known as {many}");
        assert_eq!(fill("{verdict Maybe}"), "nothing is known as {verdict Maybe}");
        assert_eq!(fill("{max_cases"), "a brace stays open in: {max_cases");
    }
}
