use std::ops::Range;

use common::text::is_space;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token<'a> {
    Directive(&'a str),
    EndOfDirective,
    Header { name: &'a str, quoted: bool },
    Word(&'a str),
    Number,
    Text,
    Letter,
    Scope,
    Arrow,
    Mark(u8),
}

#[derive(Debug, Clone)]
pub struct Lexer<'a> {
    source: &'a str,
    start: usize,
    at: usize,
    line_is_new: bool,
    in_directive: bool,
    wants_header: bool,
}

const RAW_PREFIXES: [&str; 5] = ["R", "LR", "uR", "UR", "u8R"];
const LONGEST_DELIMITER: usize = 16;

fn is_word_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || matches!(byte, b'_' | b'$') || !byte.is_ascii()
}

fn is_word(byte: u8) -> bool {
    is_word_start(byte) || byte.is_ascii_digit()
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self { source, start: 0, at: 0, line_is_new: true, in_directive: false, wants_header: false }
    }

    pub fn span(&self) -> Range<usize> {
        self.start..self.at
    }

    fn bytes(&self) -> &'a [u8] {
        self.source.as_bytes()
    }

    fn peek(&self, ahead: usize) -> Option<u8> {
        self.bytes().get(self.at + ahead).copied()
    }

    fn rest(&self) -> &'a [u8] {
        self.bytes().get(self.at..).unwrap_or_default()
    }

    fn slice(&self, from: usize, to: usize) -> &'a str {
        self.source.get(from..to).unwrap_or_default()
    }

    fn skip_while(&mut self, test: impl Fn(u8) -> bool) {
        self.at += self.rest().iter().position(|&byte| !test(byte)).unwrap_or(self.rest().len());
    }

    fn splice(&self) -> Option<usize> {
        if self.peek(0) != Some(b'\\') {
            return None;
        }
        let blanks =
            self.rest().iter().skip(1).take_while(|byte| matches!(byte, b' ' | b'\t' | b'\r' | 0x0B | 0x0C)).count();
        (self.peek(1 + blanks) == Some(b'\n')).then_some(blanks + 2)
    }

    fn skip_line(&mut self) {
        while let Some(byte) = self.peek(0) {
            match self.splice() {
                Some(length) => self.at += length,
                None if byte == b'\n' => return,
                None => self.at += 1,
            }
        }
    }

    fn skip_comment(&mut self) {
        let rest = self.slice(self.at + 2, self.source.len());
        self.at = rest.find("*/").map_or(self.source.len(), |length| self.at + 2 + length + 2);
    }

    fn skip_space(&mut self) -> bool {
        let start = self.at;
        while let Some(byte) = self.peek(0) {
            match (byte, self.peek(1)) {
                (b'\n', _) if self.in_directive => break,
                (b'\n', _) => {
                    self.at += 1;
                    self.line_is_new = true;
                }
                (b'/', Some(b'/')) => self.skip_line(),
                (b'/', Some(b'*')) => self.skip_comment(),
                (b'\\', _) => match self.splice() {
                    Some(length) => self.at += length,
                    None => break,
                },
                _ if byte.is_ascii() => {
                    if !is_space(byte.into()) {
                        break;
                    }
                    self.at += 1;
                }
                _ => match self.slice(self.at, self.source.len()).chars().next().filter(|&c| is_space(c)) {
                    Some(space) => self.at += space.len_utf8(),
                    None => break,
                },
            }
        }
        self.at > start
    }

    fn word(&mut self) -> &'a str {
        let start = self.at;
        if self.peek(0).is_some_and(is_word_start) {
            self.skip_while(is_word);
        }
        self.slice(start, self.at)
    }

    fn quoted(&mut self, quote: u8) {
        self.at += 1;
        while let Some(byte) = self.peek(0) {
            match byte {
                b'\n' => return,
                b'\\' => self.at += self.splice().unwrap_or(2),
                _ => {
                    self.at += 1;
                    if byte == quote {
                        return;
                    }
                }
            }
        }
        self.at = self.source.len();
    }

    fn raw_string(&mut self) -> bool {
        let open = self.slice(self.at + 1, self.source.len());
        let Some((delimiter, contents)) = open.split_once('(') else { return false };
        let strange = |c: char| c == ')' || c == '\\' || c == '"' || c.is_whitespace();
        if delimiter.len() > LONGEST_DELIMITER || delimiter.contains(strange) {
            return false;
        }
        let end = format!("){delimiter}\"");
        self.at = contents
            .find(&end)
            .map_or(self.source.len(), |length| self.at + 1 + delimiter.len() + 1 + length + end.len());
        true
    }

    fn header(&mut self) -> Option<Token<'a>> {
        let (quoted, end) = match self.peek(0)? {
            b'<' => (false, b'>'),
            b'"' => (true, b'"'),
            _ => return None,
        };
        let length = self.rest().iter().skip(1).position(|&byte| byte == end || byte == b'\n')?;
        if self.peek(1 + length) != Some(end) {
            return None;
        }
        let name = self.slice(self.at + 1, self.at + 1 + length);
        self.at += length + 2;
        Some(Token::Header { name, quoted })
    }

    fn number(&mut self) {
        while let Some(byte) = self.peek(0) {
            match byte {
                b'e' | b'E' | b'p' | b'P' if matches!(self.peek(1), Some(b'+' | b'-')) => self.at += 2,
                b'.' => self.at += 1,
                b'\'' if self.peek(1).is_some_and(is_word) => self.at += 2,
                _ if is_word(byte) => self.at += 1,
                _ => return,
            }
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        self.skip_space();
        self.start = self.at;
        let wants_header = std::mem::take(&mut self.wants_header);
        let byte = match self.peek(0) {
            None | Some(b'\n') if self.in_directive => {
                self.in_directive = false;
                return Some(Token::EndOfDirective);
            }
            None => return None,
            Some(byte) => byte,
        };
        let starts_line = std::mem::take(&mut self.line_is_new);
        if byte == b'#' && starts_line && !self.in_directive {
            self.at += 1;
            self.in_directive = true;
            self.skip_space();
            let name = self.word();
            self.wants_header = matches!(name, "include" | "include_next" | "import");
            return Some(Token::Directive(name));
        }
        if let Some(header) = wants_header.then(|| self.header()).flatten() {
            return Some(header);
        }
        Some(match byte {
            b'"' => {
                self.quoted(byte);
                Token::Text
            }
            b'\'' => {
                self.quoted(byte);
                Token::Letter
            }
            b'0'..=b'9' => {
                self.number();
                Token::Number
            }
            b'.' if self.peek(1).is_some_and(|next| next.is_ascii_digit()) => {
                self.number();
                Token::Number
            }
            _ if is_word_start(byte) => {
                let word = self.word();
                if self.peek(0) == Some(b'"') && RAW_PREFIXES.contains(&word) && self.raw_string() {
                    Token::Text
                } else {
                    Token::Word(word)
                }
            }
            b':' if self.peek(1) == Some(b':') => {
                self.at += 2;
                Token::Scope
            }
            b'-' if self.peek(1) == Some(b'>') => {
                self.at += 2;
                Token::Arrow
            }
            _ => {
                self.at += 1;
                Token::Mark(byte)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn words(source: &str) -> Vec<&str> {
        Lexer::new(source).filter_map(|token| if let Token::Word(word) = token { Some(word) } else { None }).collect()
    }

    #[test]
    fn words_in_comments_strings_and_numbers_are_not_words() {
        assert_eq!(words("a // b \\\n c\nd /* e\n f */ g \"h \\\" i\" j 'k' l"), ["a", "d", "g", "j", "l"]);
        assert_eq!(words("1'000'000 x 0xFF'FF y 1.5e-3f z .5m"), ["x", "y", "z"]);
        assert_eq!(words("R\"x(a \" b)x\" c u8R\"(d)\" e LR\"(f"), ["c", "e"]);
        assert_eq!(words("u8'\"' a R\"no raw\" b"), ["u8", "a", "R", "b"]);
        assert_eq!(words("case'a': b"), ["case", "b"]);
        assert_eq!(words("\"never closed\nnext"), ["next"]);
        assert_eq!(words("// ends in a splice \\  \r\nstill a comment\nafter"), ["after"]);
        assert_eq!(words("/* never closed: try"), Vec::<&str>::new());
        assert_eq!(words("née 変数"), ["née", "変数"]);
    }

    #[test]
    fn a_directive_ends_with_its_line_and_the_lines_spliced_to_it() {
        let tokens = |source| Lexer::new(source).collect::<Vec<_>>();
        assert_eq!(
            tokens("#define A \\\n b\n# /* c */ include <map> // d\nx #y"),
            [
                Token::Directive("define"),
                Token::Word("A"),
                Token::Word("b"),
                Token::EndOfDirective,
                Token::Directive("include"),
                Token::Header { name: "map", quoted: false },
                Token::EndOfDirective,
                Token::Word("x"),
                Token::Mark(b'#'),
                Token::Word("y"),
            ]
        );
        let header = Token::Header { name: "a b.h", quoted: true };
        assert_eq!(tokens("/* c */ #include\"a b.h\""), [Token::Directive("include"), header, Token::EndOfDirective]);
        assert_eq!(tokens("#include <a\n")[1..], [Token::Mark(b'<'), Token::Word("a"), Token::EndOfDirective]);
        assert_eq!(tokens("#"), [Token::Directive(""), Token::EndOfDirective]);
    }

    proptest! {
        #[test]
        fn any_text_can_be_read_to_its_end(source in r#"([a-zR#"'/*\\\n<>(){}:.0-9 é-]|//|/\*|\*/|R"\(|\\\n){0,60}"#) {
            let count = Lexer::new(&source).count();
            prop_assert!(count <= 2 * source.len() + 1);
        }

        #[test]
        fn each_token_has_a_place_of_its_own(source in r#"([a-zR#"'/*\\\n<>(){}:.0-9 é-]|//|/\*|\*/|R"\(|\\\n){0,60}"#) {
            let mut lexer = Lexer::new(&source);
            let mut end = 0;
            while lexer.next().is_some() {
                let span = lexer.span();
                prop_assert!(end <= span.start && source.get(span.clone()).is_some());
                end = span.end;
            }
        }
    }
}
