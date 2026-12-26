use serde::Deserialize;
use serde_json::Value;

use crate::samples::{Sample, clean};
use crate::{Statement, read};

pub const LINK_START: &str = "#import=";

#[derive(Debug, Deserialize)]
struct Page {
    text: String,
    #[serde(default)]
    samples: Value,
}

fn percent_decoded(text: &str) -> Option<String> {
    let mut bytes = text.bytes();
    let digit = |byte: u8| -> Option<u8> { u8::try_from(char::from(byte).to_digit(16)?).ok() };
    let mut decoded = Vec::with_capacity(text.len());
    while let Some(byte) = bytes.next() {
        decoded.push(if byte == b'%' { 16 * digit(bytes.next()?)? + digit(bytes.next()?)? } else { byte });
    }
    String::from_utf8(decoded).ok()
}

fn exact_samples(samples: Value) -> Vec<Sample> {
    let Value::Array(pairs) = samples else { return Vec::new() };
    let pairs = pairs.into_iter().filter_map(|pair| serde_json::from_value::<(String, String)>(pair).ok());
    pairs.map(|(input, expected)| Sample { input: clean(&input), expected: clean(&expected) }).collect()
}

pub fn read_link(hash: &str) -> Option<Statement> {
    let page: Page = serde_json::from_str(&percent_decoded(hash.strip_prefix(LINK_START)?)?).ok()?;
    let statement = read(&page.text)?;
    let samples = exact_samples(page.samples);
    Some(if samples.is_empty() { statement } else { Statement { samples, ..statement } })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "D1. Easy\ntime limit per test\n1 second\nmemory limit per test\n64 megabytes\nExample\nInput\n1 2\nOutput\n3\n";

    fn link(json: &str) -> String {
        let encoded = json.bytes().map(|byte| format!("%{byte:02x}")).collect::<Vec<_>>().concat();
        format!("{LINK_START}{encoded}")
    }

    fn page(rest: &str) -> String {
        link(&format!("{{\"text\":{}{rest}}}", Value::from(TEXT)))
    }

    fn pairs(statement: &Statement) -> Vec<(&str, &str)> {
        statement.samples.iter().map(|sample| (sample.input.as_str(), sample.expected.as_str())).collect()
    }

    #[test]
    fn a_link_gives_the_statement_with_the_exact_samples_of_the_page() {
        let read =
            read_link(&page(r#","samples":[["1  2\n\n3\n","6\n"],["4",""]],"url":"https://codeforces.com""#)).unwrap();
        assert_eq!((read.name.as_str(), read.time_limit_ms), ("D1. Easy", Some(1000)));
        assert_eq!(pairs(&read), [("1  2\n\n3", "6"), ("4", "")]);
    }

    #[test]
    fn a_link_can_come_from_anyone_so_it_is_checked() {
        for json in ["", "{", "null", "[]", r#"{"text":5}"#, r#"{"text":"nothing here"}"#, &"[".repeat(100_000)] {
            assert_eq!(read_link(&link(json)), None);
        }
        for hash in ["#import=%E0%A4%A", "#import=%zz", "#import=%4", "#import=%ff", "#other", ""] {
            assert_eq!(read_link(hash), None);
        }
        let odd = page(r#","samples":[["1"],[1,2],"x",null,["8","9","10"]],"source":"int main() {}""#);
        assert_eq!(pairs(&read_link(&odd).unwrap()), [("1 2", "3")]);
        assert_eq!(pairs(&read_link(&page(r#","samples":"none""#)).unwrap()), [("1 2", "3")]);
    }
}
