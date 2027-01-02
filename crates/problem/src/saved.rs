use browser::{Json, Text};
use common::limits::LIMITS;
use common::number::{show, whole};
use common::text::{bytes, plural};
use judge::Settings;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::files::{Files, download_base, is_file_name};
use crate::{Problem, TestCase};

const KIND: &str = "skeletal-problem";
const VERSION: f64 = 1.0;
const ENDING: &str = ".skeletal.json";
const LONGEST_CHOICE: usize = 32;

const NOT_A_PROBLEM: &str = "It isn’t a problem downloaded from Skeletal.";
const DAMAGED: &str = "It is damaged: it doesn’t say which version of Skeletal saved it.";
const TOO_NEW: &str =
    "A newer version of Skeletal saved it. Reload the page to get that version, then open the file again.";

pub fn saved_name(problem_name: &str) -> String {
    format!("{}{ENDING}", download_base(problem_name))
}

pub fn too_big_to_save(size: f64) -> Option<String> {
    let most = f64::from(LIMITS.problem_file_bytes);
    (size > most).then(|| {
        let (size, most) = (bytes(size), bytes(most));
        format!(
            "This problem takes {size}, and a problem file can hold {most}. Clear a large case or delete a file first."
        )
    })
}

pub fn save(problem: &Problem) -> Vec<Text> {
    let Problem { name, std, settings, source, tests, files } = problem;
    let Settings { time_limit_ms, memory_limit_mb, checker, eps } = settings;
    let part = |text: &str| Text::from(text);
    let between = |at: usize| if at == 0 { "\n    " } else { ",\n    " };
    let mut parts = vec![
        part(&format!("{{\n  \"kind\": {},\n  \"version\": {},\n", json!(KIND), show(VERSION))),
        part(&format!("  \"name\": {},\n  \"std\": {},\n", json!(name), json!(std))),
        part(&format!("  \"timeLimitMs\": {time_limit_ms},\n  \"memoryLimitMb\": {memory_limit_mb},\n")),
        part(&format!("  \"checker\": {},\n  \"eps\": {},\n", json!(checker), show(*eps))),
        part("  \"source\": "),
        source.as_json(),
        part(",\n  \"tests\": ["),
    ];
    for (at, test) in tests.iter().enumerate() {
        let expected = test.expected.as_ref().map_or_else(|| part("null"), Text::as_json);
        let start = part(&format!("{}{{ \"input\": ", between(at)));
        parts.extend([start, test.input.as_json(), part(", \"expected\": "), expected, part(" }")]);
    }
    parts.push(part("\n  ],\n  \"files\": {"));
    for (at, (name, text)) in files.iter().enumerate() {
        parts.extend([part(&format!("{}{}: ", between(at), json!(name))), text.as_json()]);
    }
    parts.push(part("\n  }\n}\n"));
    parts
}

#[derive(Debug, Clone, PartialEq)]
pub struct Opened {
    pub problem: Problem,
    pub left_out: Option<String>,
}

struct Reader {
    data: Json,
    cases: usize,
    files: usize,
    texts: usize,
    has_odd_settings: bool,
}

impl Reader {
    fn setting<T>(&mut self, name: &str, read: impl FnOnce(&Json) -> Option<T>) -> Option<T> {
        let found = read(&self.data.get(name)?);
        self.has_odd_settings |= found.is_none();
        found
    }

    fn number(&mut self, name: &str, least: f64, most: f64) -> Option<f64> {
        let given = self.setting(name, Json::number)?;
        let allowed = given.clamp(least, most);
        self.has_odd_settings |= allowed != given;
        Some(allowed)
    }

    fn whole(&mut self, name: &str, least: u32, most: u32) -> Option<u32> {
        let given = self.number(name, least.into(), most.into())?;
        self.has_odd_settings |= given.fract() != 0.0;
        Some(whole(given))
    }

    fn text(&mut self, text: &Text, room: usize) -> Text {
        let text = text.unix_newlines();
        self.texts += usize::from(text.units() > room);
        text.first_units(room)
    }

    fn cases(&mut self) -> Vec<TestCase> {
        let mut tests = Vec::new();
        for item in self.data.get("tests").map_or_default(|tests| tests.items()) {
            let field = |name| item.get(name).and_then(|text| text.text());
            match field("input") {
                Some(input) if tests.len() < LIMITS.max_cases as usize => {
                    let room = LIMITS.case_chars as usize;
                    let expected = field("expected").map(|text| self.text(&text, room));
                    tests.push(TestCase::new(self.text(&input, room), expected));
                }
                _ => self.cases += 1,
            }
        }
        tests
    }

    fn files(&mut self) -> Files {
        let mut files = Files::default();
        for (name, text) in self.data.get("files").map_or_default(|files| files.entries()) {
            match text.text() {
                Some(text) if files.len() < LIMITS.max_files as usize && is_file_name(&name) => {
                    let text = self.text(&text, files.room_for(&name));
                    files.set(&name, &text);
                }
                _ => self.files += 1,
            }
        }
        files
    }

    fn left_out(&self) -> Option<String> {
        let some = |count: usize, word: &str| (count > 0).then(|| plural(count, word));
        let parts = [
            some(self.cases, "case"),
            some(self.files, "file"),
            some(self.texts, "text").map(|texts| format!("the end of {texts} over the size limit")),
            self.has_odd_settings.then(|| "settings with values that aren’t allowed".into()),
        ];
        let parts: Vec<_> = parts.into_iter().flatten().collect();
        (!parts.is_empty()).then(|| parts.join(", "))
    }
}

fn choice<T: DeserializeOwned>(value: &Json) -> Option<T> {
    let name = value.text()?.first_units(LONGEST_CHOICE).read();
    serde_json::from_value(Value::String(name)).ok()
}

pub fn open(contents: &Text, fresh: Problem) -> Result<Opened, String> {
    let is_ours = |data: &Json| data.get("kind").and_then(|kind| kind.text()) == Some(KIND.into());
    let data = Json::parse(contents).filter(is_ours).ok_or(NOT_A_PROBLEM)?;
    match data.get("version").and_then(|version| version.number()) {
        None => return Err(DAMAGED.into()),
        Some(version) if version > VERSION => return Err(TOO_NEW.into()),
        Some(_) => {}
    }
    let mut reader = Reader { data, cases: 0, files: 0, texts: 0, has_odd_settings: false };
    let (tests, files) = (reader.cases(), reader.files());
    let name = reader.setting("name", Json::text);
    let source = reader.setting("source", Json::text);
    let time_limit_ms = reader.whole("timeLimitMs", LIMITS.min_time_ms, LIMITS.max_time_ms);
    let memory_limit_mb = reader.whole("memoryLimitMb", LIMITS.min_memory_mb, LIMITS.max_memory_mb);
    let problem = Problem {
        name: name.map_or(fresh.name, |name| reader.text(&name, LIMITS.name_chars as usize).read()),
        std: reader.setting("std", choice).unwrap_or(fresh.std),
        settings: Settings {
            time_limit_ms: time_limit_ms.unwrap_or(fresh.settings.time_limit_ms),
            memory_limit_mb: memory_limit_mb.unwrap_or(fresh.settings.memory_limit_mb),
            checker: reader.setting("checker", choice).unwrap_or(fresh.settings.checker),
            eps: reader.number("eps", 0.0, 1.0).unwrap_or(fresh.settings.eps),
        },
        source: source.map_or(fresh.source, |source| reader.text(&source, LIMITS.file_chars as usize)),
        tests: if tests.is_empty() { fresh.tests } else { tests },
        files,
    };
    Ok(Opened { problem, left_out: reader.left_out() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use judge::{Checker, DEFAULT_SETTINGS};
    use proptest::prelude::*;
    use source::Standard;

    fn fresh() -> Problem {
        Problem::new("int main() {}\n".into())
    }

    fn full() -> Problem {
        let mut problem = Problem {
            name: "B. Two “Arrays”".into(),
            std: Standard::Cpp20,
            settings: Settings { time_limit_ms: 1500, memory_limit_mb: 512, checker: Checker::Float, eps: 1e-9 },
            source: "#include <cstdio>\nint main() { puts(\"\\u2264 ≤ 😀\t\"); }\n".into(),
            tests: vec![
                TestCase::new("3\n1 2 3\n".into(), Some("6\n".into())),
                TestCase::new("".into(), None),
                TestCase::new(" \\ \"quoted\" \u{1}".into(), Some("".into())),
            ],
            files: Files::default(),
        };
        for (name, text) in [("7", "seven"), ("__proto__", "x"), ("gen.cpp", "int main() {}"), ("in1", "5\n1 2\n")] {
            problem.files.set(name, &text.into());
        }
        problem
    }

    fn saved(problem: &Problem) -> String {
        save(problem).iter().map(Text::read).collect::<Vec<_>>().concat()
    }

    fn file(rest: &str) -> Text {
        Text::from(&*format!("{{\"kind\":\"skeletal-problem\",\"version\":1{rest}}}"))
    }

    fn opened(contents: &Text) -> Opened {
        open(contents, fresh()).unwrap()
    }

    fn texts(problem: &Problem) -> Vec<(String, Option<String>)> {
        problem.tests.iter().map(|test| (test.input.read(), test.expected.as_ref().map(Text::read))).collect()
    }

    fn same_but_for_case_ids(one: &Problem, other: &Problem) {
        assert_eq!(texts(one), texts(other));
        assert_eq!(Problem { tests: Vec::new(), ..one.clone() }, Problem { tests: Vec::new(), ..other.clone() });
    }

    #[test]
    fn a_problem_file_brings_back_exactly_what_was_saved_in_plain_json() {
        let problem = full();
        let contents = saved(&problem);
        let Opened { problem: back, left_out } = opened(&Text::from(&*contents));
        same_but_for_case_ids(&back, &problem);
        assert_eq!(left_out, None);
        let lines: Vec<_> = contents.lines().take(9).collect();
        let expected = [
            "{",
            "  \"kind\": \"skeletal-problem\",",
            "  \"version\": 1,",
            "  \"name\": \"B. Two “Arrays”\",",
            "  \"std\": \"c++20\",",
            "  \"timeLimitMs\": 1500,",
            "  \"memoryLimitMb\": 512,",
            "  \"checker\": \"float\",",
            "  \"eps\": 1e-9,",
        ];
        assert_eq!(lines, expected);
        assert!(contents.ends_with("\n    \"in1\": \"5\\n1 2\\n\"\n  }\n}\n"));
    }

    #[test]
    fn a_problem_with_no_cases_or_files_opens_with_the_empty_case_of_a_new_one() {
        let problem = Problem { tests: Vec::new(), ..fresh() };
        same_but_for_case_ids(&opened(&Text::from(&*saved(&problem))).problem, &fresh());
    }

    #[test]
    fn a_file_from_when_problems_had_an_address_opens_without_it() {
        let Opened { problem, left_out } = opened(&file(r#","name":"A","url":"https://codeforces.com/contest/1""#));
        same_but_for_case_ids(&problem, &Problem { name: "A".into(), ..fresh() });
        assert_eq!(left_out, None);
    }

    #[test]
    fn a_problem_file_is_named_after_the_problem() {
        assert_eq!(saved_name("A. Two Buttons"), "A_Two_Buttons.skeletal.json");
        assert_eq!(saved_name("  "), "Untitled-problem.skeletal.json");
    }

    #[test]
    fn a_file_that_is_no_problem_is_damaged_or_too_new_is_refused() {
        let refused = |contents: &str| open(&contents.into(), fresh()).unwrap_err();
        let others = [
            "",
            "int main() {}",
            "{\"kind\":\"skeletal-problem\",\"version\":1,\"source\":\"cut of",
            "[]",
            "null",
            "{}",
            "{\"kind\":\"other\",\"version\":1}",
        ];
        for contents in others {
            assert_eq!(refused(contents), NOT_A_PROBLEM);
        }
        assert_eq!(refused("{\"kind\":\"skeletal-problem\"}"), DAMAGED);
        assert_eq!(refused("{\"kind\":\"skeletal-problem\",\"version\":2}"), TOO_NEW);
    }

    #[test]
    fn a_byte_order_mark_or_windows_newlines_that_an_editor_added_change_nothing() {
        let texts_in = r#","source":"a\r\nb","tests":[{"input":"1\r\n2","expected":"3\r"}],"files":{"in1":"4\r\n5"}"#;
        let Opened { problem, left_out } = opened(&Text::from("\u{FEFF}").join(&file(texts_in)));
        assert_eq!(problem.source, "a\nb".into());
        assert_eq!(texts(&problem), [("1\n2".into(), Some("3\n".into()))]);
        assert_eq!(problem.files.get("in1"), Some(&"4\n5".into()));
        assert_eq!(left_out, None);
    }

    #[test]
    fn what_a_file_leaves_out_stays_as_in_a_new_problem() {
        let Opened { problem, left_out } = opened(&file(r#","name":"Only a name""#));
        same_but_for_case_ids(&problem, &Problem { name: "Only a name".into(), ..fresh() });
        assert_eq!(left_out, None);
    }

    #[test]
    fn a_file_is_held_to_the_same_limits_as_typing_and_what_is_left_out_is_said() {
        let cases: Vec<_> = (0..22).map(|number| format!(r#"{{"input":"{number}","expected":""}}"#)).collect();
        let Opened { problem, left_out } = opened(&file(&format!(
            r#","name":7,"timeLimitMs":60000,"memoryLimitMb":"much","checker":"toString","std":"c++98","eps":-1,
               "tests":[{},"text",{{"input":5}}],"files":{{"../etc/passwd":"x","in1":7,"ok":"fine"}}"#,
            cases.join(",")
        )));
        let settings = Settings { time_limit_ms: 10_000, eps: 0.0, ..DEFAULT_SETTINGS };
        assert_eq!((problem.name.as_str(), problem.std, problem.settings), ("", Standard::Cpp23, settings));
        assert_eq!(problem.tests.len(), LIMITS.max_cases as usize);
        assert_eq!(problem.files.names().collect::<Vec<_>>(), ["ok"]);
        assert_eq!(left_out.unwrap(), "4 cases, 2 files, settings with values that aren’t allowed");
    }

    #[test]
    fn a_limit_that_is_no_whole_number_is_rounded_and_said() {
        let Opened { problem, left_out } = opened(&file(r#","timeLimitMs":1500.5,"memoryLimitMb":64"#));
        assert_eq!((problem.settings.time_limit_ms, problem.settings.memory_limit_mb), (1501, 64));
        assert_eq!(left_out.unwrap(), "settings with values that aren’t allowed");
    }

    #[test]
    fn texts_that_are_too_long_are_cut_one_at_a_time_and_in_all() {
        let (file_chars, case_chars) = (LIMITS.file_chars as usize, LIMITS.case_chars as usize);
        let full = "x".repeat(file_chars);
        let files: Vec<_> = (0..10).map(|number| format!("\"f{number}\":\"{full}\"")).collect();
        let input = "1".repeat(case_chars);
        let cases = format!(r#","tests":[{{"input":"{input}22","expected":null}}],"files":{{{}}}"#, files.join(","));
        let Opened { problem, left_out } = opened(&file(&cases));
        assert_eq!(problem.tests[0].input, Text::from(&*input));
        let kept: usize = problem.files.iter().map(|(_, text)| text.units()).sum();
        assert_eq!(kept, LIMITS.total_file_chars as usize);
        assert_eq!(left_out.unwrap(), "the end of 3 texts over the size limit");
    }

    #[test]
    fn a_problem_that_would_be_too_big_to_open_is_turned_down_before_it_is_saved() {
        let most = f64::from(LIMITS.problem_file_bytes);
        assert_eq!(too_big_to_save(most), None);
        assert!(too_big_to_save(most + 1.0).unwrap().contains("a problem file can hold 256 MB"));
    }

    proptest! {
        #[test]
        fn any_text_survives_being_saved(name in "\\PC{0,40}", source in "[ -~\n\té😀\u{0}]{0,80}", input in "\\PC{0,40}") {
            let mut problem = Problem { name, source: Text::from(&*source), ..fresh() };
            problem.tests = vec![TestCase::new(Text::from(&*input), None)];
            problem.files.set("in1", &Text::from(&*source));
            let Opened { problem: back, left_out } = opened(&Text::from(&*saved(&problem)));
            same_but_for_case_ids(&back, &problem);
            prop_assert_eq!(left_out, None);
        }
    }
}
