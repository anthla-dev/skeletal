use serde_json::Value;

const TRUNCATED: &str = "[Truncated]";
const SOURCE: &str = "<source>";
const FIRST_SIGNAL: i32 = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    pub truncated: bool,
    pub ran: bool,
    pub ms: Option<u32>,
    pub build: Option<Box<Answer>>,
}

pub fn signal(code: i32) -> Option<&'static str> {
    match code - FIRST_SIGNAL {
        4 => Some("Illegal instruction"),
        6 => Some("Aborted"),
        7 => Some("Bus error"),
        8 => Some("Floating point exception"),
        9 => Some("Killed"),
        11 => Some("Segmentation fault"),
        _ => None,
    }
}

impl Answer {
    pub fn read(body: &str, name: &str) -> Option<Self> {
        Self::from_value(&serde_json::from_str(body).ok()?, name)
    }

    fn from_value(json: &Value, name: &str) -> Option<Self> {
        let fields = json.as_object()?;
        let is_true = |field: &str| fields.get(field) == Some(&Value::Bool(true));
        let truncated = is_true("truncated");
        let ran = is_true("didExecute");
        let printed = |field: &str, name: Option<&str>| {
            let mut lines = lines(fields.get(field))?;
            if truncated && lines.last() == Some(&TRUNCATED) {
                lines.pop();
            }
            Some(lines.into_iter().fold(String::new(), |text, line| {
                let line = name.map_or_else(|| line.into(), |name| line.replace(SOURCE, name));
                text + &line + "\n"
            }))
        };
        Some(Self {
            code: exit_code(fields.get("code")?)?,
            stdout: printed("stdout", (!ran).then_some(name))?,
            stderr: printed("stderr", Some(name))?,
            timed_out: is_true("timedOut"),
            truncated,
            ran,
            ms: fields.get("execTime").and_then(milliseconds),
            build: match fields.get("buildResult") {
                Some(build) => Some(Box::new(Self::from_value(build, name)?)),
                None => None,
            },
        })
    }
}

fn lines(field: Option<&Value>) -> Option<Vec<&str>> {
    match field {
        None | Some(Value::Null) => Some(Vec::new()),
        Some(value) => value.as_array()?.iter().map(|line| line.get("text")?.as_str()).collect(),
    }
}

fn exit_code(value: &Value) -> Option<i32> {
    let code = value.as_f64()?;
    #[expect(clippy::cast_possible_truncation, reason = "a code out of range is still an error, whichever it is")]
    Some(code as i32)
}

fn milliseconds(value: &Value) -> Option<u32> {
    let ms = match value {
        Value::Number(number) => number.as_f64()?,
        Value::String(text) => text.trim().parse().ok()?,
        _ => return None,
    };
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "rounded, and held to the range")]
    ms.is_finite().then(|| ms.round().clamp(0.0, f64::from(u32::MAX)) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn read(json: &Value) -> Option<Answer> {
        Answer::read(&json.to_string(), "brute.cpp")
    }

    fn answer() -> Answer {
        Answer {
            code: 0,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            truncated: false,
            ran: false,
            ms: None,
            build: None,
        }
    }

    #[test]
    fn the_compiler_s_messages_name_the_file_and_keep_their_colours() {
        let json = json!({
            "code": 1,
            "stdout": [],
            "stderr": [{ "text": "\u{1b}[01m\u{1b}[K<source>:3:5:\u{1b}[m\u{1b}[K error" }, { "text": "    3 | int a = ;" }],
            "timedOut": false,
        });
        let stderr = "\u{1b}[01m\u{1b}[Kbrute.cpp:3:5:\u{1b}[m\u{1b}[K error\n    3 | int a = ;\n";
        assert_eq!(read(&json), Some(Answer { code: 1, stderr: stderr.into(), ..answer() }));
    }

    #[test]
    fn what_a_program_prints_is_left_alone() {
        let json = json!({
            "code": 139, "didExecute": true, "execTime": "14.6", "truncated": true,
            "stdout": [{ "text": "<source>" }, { "text": "[Truncated]" }],
            "stderr": [{ "text": "<source>:1: runtime error" }],
            "buildResult": { "code": 0, "stderr": [{ "text": "<source>: warning" }] },
        });
        assert_eq!(
            read(&json),
            Some(Answer {
                code: 139,
                stdout: "<source>\n".into(),
                stderr: "brute.cpp:1: runtime error\n".into(),
                truncated: true,
                ran: true,
                ms: Some(15),
                build: Some(Box::new(Answer { stderr: "brute.cpp: warning\n".into(), ..answer() })),
                ..answer()
            })
        );
    }

    #[test]
    fn anything_that_is_not_an_answer_is_refused() {
        for json in [
            json!(null),
            json!([]),
            json!({}),
            json!({ "code": "0" }),
            json!({ "code": 0, "stdout": "text" }),
            json!({ "code": 0, "stderr": [{ "line": 1 }] }),
            json!({ "code": 0, "buildResult": null }),
        ] {
            assert_eq!(read(&json), None, "{json}");
        }
        assert_eq!(Answer::read("<html>", ""), None);
        let odd = json!({ "code": -1, "execTime": "soon", "timedOut": "yes", "stdout": null });
        assert_eq!(read(&odd), Some(Answer { code: -1, ..answer() }));
    }

    #[test]
    fn signals_have_names() {
        assert_eq!(
            [139, 134, 136, 137, 1, 127, 128].map(signal),
            [
                Some("Segmentation fault"),
                Some("Aborted"),
                Some("Floating point exception"),
                Some("Killed"),
                None,
                None,
                None,
            ]
        );
    }
}
