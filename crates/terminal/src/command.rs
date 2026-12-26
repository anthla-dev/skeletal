use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Redirect {
    pub(crate) file: String,
    pub(crate) appends: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Command {
    pub(crate) words: Vec<String>,
    pub(crate) input: Option<String>,
    pub(crate) output: Option<Redirect>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum When {
    Always,
    IfTheLastOneWorked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Step {
    pub(crate) when: When,
    pub(crate) command: Command,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mistake {
    OpenQuote,
    Pipe,
    Near(&'static str),
    NoCommand,
    NothingAfterAnd,
}

impl fmt::Display for Mistake {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OpenQuote => f.write_str("unmatched quote"),
            Self::Pipe => f.write_str("pipes aren’t supported here; use < and > with files"),
            Self::Near(operator) => write!(f, "syntax error near {operator}"),
            Self::NoCommand => f.write_str("missing command"),
            Self::NothingAfterAnd => f.write_str("syntax error: nothing after &&"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Word(String),
    Operator(&'static str),
}

const OPERATORS: [&str; 8] = ["&&", "||", ">>", ";", "<", ">", "|", "&"];

fn word(line: &str) -> Result<(String, &str), Mistake> {
    let mut word = String::new();
    let mut chars = line.chars();
    loop {
        let before = chars.as_str();
        match chars.next() {
            None | Some(' ' | '\t' | ';' | '<' | '>' | '|' | '&') => return Ok((word, before)),
            Some('\'') => {
                let (quoted, rest) = chars.as_str().split_once('\'').ok_or(Mistake::OpenQuote)?;
                word.push_str(quoted);
                chars = rest.chars();
            }
            Some('"') => loop {
                match chars.next().ok_or(Mistake::OpenQuote)? {
                    '"' => break,
                    '\\' if chars.as_str().starts_with(['"', '\\']) => word.extend(chars.next()),
                    c => word.push(c),
                }
            },
            Some('\\') => word.push(chars.next().unwrap_or('\\')),
            Some(c) => word.push(c),
        }
    }
}

fn tokens(line: &str) -> Result<Vec<Token>, Mistake> {
    let mut tokens = Vec::new();
    let mut rest = line.trim_start_matches([' ', '\t']);
    while !rest.is_empty() {
        let operator = OPERATORS.iter().find_map(|operator| Some((*operator, rest.strip_prefix(operator)?)));
        let (token, after) = match operator {
            Some((operator, after)) => (Token::Operator(operator), after),
            None => word(rest).map(|(word, after)| (Token::Word(word), after))?,
        };
        tokens.push(token);
        rest = after.trim_start_matches([' ', '\t']);
    }
    Ok(tokens)
}

pub(crate) fn parse(line: &str) -> Result<Vec<Step>, Mistake> {
    let mut steps = Vec::new();
    let mut when = When::Always;
    let mut command = Command::default();
    let mut tokens = tokens(line)?.into_iter();
    while let Some(token) = tokens.next() {
        let operator = match token {
            Token::Word(word) => {
                command.words.push(word);
                continue;
            }
            Token::Operator(operator) => operator,
        };
        match operator {
            "<" | ">" | ">>" => {
                let Some(Token::Word(file)) = tokens.next() else { return Err(Mistake::Near(operator)) };
                if operator == "<" {
                    command.input = Some(file);
                } else {
                    command.output = Some(Redirect { file, appends: operator == ">>" });
                }
            }
            "&&" | ";" => {
                if command.words.is_empty() {
                    return Err(Mistake::Near(operator));
                }
                steps.push(Step { when, command: std::mem::take(&mut command) });
                when = if operator == "&&" { When::IfTheLastOneWorked } else { When::Always };
            }
            "|" | "||" => return Err(Mistake::Pipe),
            _ => return Err(Mistake::Near(operator)),
        }
    }
    if !command.words.is_empty() {
        steps.push(Step { when, command });
    } else if command != Command::default() {
        return Err(Mistake::NoCommand);
    } else if when == When::IfTheLastOneWorked {
        return Err(Mistake::NothingAfterAnd);
    }
    Ok(steps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn step(when: When, words: &[&str], input: Option<&str>, output: Option<(&str, bool)>) -> Step {
        let command = Command {
            words: words.iter().map(|word| (*word).into()).collect(),
            input: input.map(Into::into),
            output: output.map(|(file, appends)| Redirect { file: file.into(), appends }),
        };
        Step { when, command }
    }

    #[test]
    fn a_line_has_words_redirections_and_steps() {
        assert_eq!(
            parse("g++ main.cpp -o sol -O2 && ./sol <in1 > out1").unwrap(),
            [
                step(When::Always, &["g++", "main.cpp", "-o", "sol", "-O2"], None, None),
                step(When::IfTheLastOneWorked, &["./sol"], Some("in1"), Some(("out1", false))),
            ]
        );
        assert_eq!(
            parse(r#"cd "D:\\stream\r3" ; echo 'a  b' "c \" d" e\ f\ >> log"#).unwrap(),
            [
                step(When::Always, &["cd", r"D:\stream\r3"], None, None),
                step(When::Always, &["echo", "a  b", "c \" d", "e f "], None, Some(("log", true))),
            ]
        );
        assert_eq!(parse("ls;").unwrap(), [step(When::Always, &["ls"], None, None)]);
        assert_eq!(parse("a\\").unwrap(), [step(When::Always, &["a\\"], None, None)]);
        assert_eq!(parse("   ").unwrap(), []);
    }

    #[test]
    fn a_mistake_is_explained() {
        for (line, message) in [
            ("./a | sort", "pipes aren’t supported here; use < and > with files"),
            ("a || b", "pipes aren’t supported here; use < and > with files"),
            ("./a <", "syntax error near <"),
            ("./a > ; b", "syntax error near >"),
            ("ls &&", "syntax error: nothing after &&"),
            ("&& ls", "syntax error near &&"),
            ("< in1 ; ls", "syntax error near ;"),
            ("a & b", "syntax error near &"),
            ("> out", "missing command"),
            ("echo \"hi", "unmatched quote"),
            ("echo 'hi", "unmatched quote"),
        ] {
            assert_eq!(parse(line).unwrap_err().to_string(), message);
        }
    }

    proptest! {
        #[test]
        fn quoted_words_come_back_as_they_were(words in prop::collection::vec("[ -~é]{0,12}", 1..6)) {
            let line: Vec<_> = words.iter().map(|word| explorer::quoted(word).into_owned()).collect();
            let steps = parse(&line.join(" ")).unwrap();
            prop_assert_eq!(&steps[0].command.words, &words);
        }

        #[test]
        fn any_line_is_read_or_refused(line in r"([ -~]|&&|>>){0,30}") {
            let _ = parse(&line);
        }
    }
}
