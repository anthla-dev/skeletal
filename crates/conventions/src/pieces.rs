use crate::Language;
use crate::language::is_in_a_word;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece<'a> {
    Code(&'a str),
    Quoted(&'a str),
    Comment(&'a str),
}

impl<'a> Piece<'a> {
    pub fn text(self) -> &'a str {
        match self {
            Self::Code(text) | Self::Quoted(text) | Self::Comment(text) => text,
        }
    }
}

#[derive(Debug, Default)]
struct Templates {
    depths: Vec<usize>,
}

impl Templates {
    fn goes_on(&mut self, letter: char) -> bool {
        match (letter, self.depths.last_mut()) {
            ('`', _) => return true,
            ('}', Some(0)) => return self.depths.pop().is_some(),
            ('{', Some(depth)) => *depth += 1,
            ('}', Some(depth)) => *depth -= 1,
            _ => {}
        }
        false
    }

    fn part(&mut self, rest: &str) -> Option<usize> {
        let mut letters = rest.char_indices();
        letters.next().filter(|&(_, first)| self.goes_on(first))?;
        while let Some((at, letter)) = letters.next() {
            match letter {
                '\\' => drop(letters.next()),
                '`' => return Some(at + 1),
                '$' if rest.get(at + 1..)?.starts_with('{') => {
                    self.depths.push(0);
                    return Some(at + 2);
                }
                _ => {}
            }
        }
        None
    }
}

pub fn pieces(language: Language, text: &str) -> Vec<Piece<'_>> {
    let (mut all, mut templates) = (Vec::new(), Templates::default());
    let (mut code, mut at) = (0, 0);
    while let Some((before, rest)) = text.split_at_checked(at).filter(|(_, rest)| !rest.is_empty()) {
        let first = |length: usize| rest.get(..length);
        let template = || if language == Language::Script { templates.part(rest) } else { None };
        let quoted = || language.quoted(before, rest).or_else(template).and_then(first).map(Piece::Quoted);
        let Some(piece) = language.comment(before, rest).and_then(first).map(Piece::Comment).or_else(quoted) else {
            at += rest.chars().next().map_or(0, char::len_utf8);
            continue;
        };
        all.extend(text.get(code..at).filter(|code| !code.is_empty()).map(Piece::Code));
        all.push(piece);
        at += piece.text().len();
        code = at;
    }
    all.extend(text.get(code..).filter(|code| !code.is_empty()).map(Piece::Code));
    all
}

pub fn lines_with_comments(language: Language, text: &str) -> Vec<usize> {
    let (mut lines, mut line) = (Vec::new(), 1);
    for piece in pieces(language, text) {
        if let Piece::Comment(_) = piece {
            lines.push(line);
        }
        line += piece.text().matches('\n').count();
    }
    lines
}

pub fn words(code: &str) -> impl Iterator<Item = &str> {
    code.split(|c| !is_in_a_word(c)).filter(|word| !word.is_empty())
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const LANGUAGES: [Language; 8] = [
        Language::Script,
        Language::Cpp,
        Language::Rust,
        Language::Json,
        Language::Css,
        Language::Settings,
        Language::Markup,
        Language::Unread,
    ];

    fn lines(path: &str, text: &str) -> Vec<usize> {
        lines_with_comments(Language::of(path).unwrap(), text)
    }

    #[test]
    fn a_comment_is_found_in_every_kind_of_file() {
        for (path, text) in [
            ("a.js", "const a = 1;\nconst b = 2; // two"),
            ("a.js", "const a = /[/]/;\nconst b = `${a}//`; /* b */"),
            ("a.mjs", "const a = (1 + 2) / 3;\n/** A */"),
            ("a.cpp", "int a = 1;\nconst char* b = \"x\"; /* b */"),
            ("stdc++.h", "#pragma once\n#include <map> // maps"),
            ("a.rs", "fn a<'a>(b: &'a str) -> char { '\"' }\nconst B: u8 = b'\\''; // b"),
            ("b.rs", "const A: &str = r#\"a \"quoted\" \\\"#;\n/// A"),
            ("a.json", "{\n  \"a\": 1, // one\n}"),
            ("a.css", "a { color: red; }\n/* b */"),
            ("a.yml", "on: push\njobs: 1 # one"),
            ("a.toml", "name = \"a\"\n# b"),
            (".gitignore", "dist\n# built"),
            ("public/_headers", "/*\n  # none"),
            ("a.html", "<p>\n<!-- a -->"),
            ("a.md", "# Title\n<!-- a -->"),
        ] {
            assert_eq!(lines(path, text), [2], "{path}: {text}");
        }
    }

    #[test]
    fn a_text_a_pattern_a_color_or_a_heading_is_no_comment() {
        for (path, text) in [
            ("a.js", "const url = 'https://godbolt.org'; const glob = \"src/**/*.js\";"),
            ("a.js", "const a = `//${{ b: `/*${c}` }}//`; const d = text.replace(/\\/\\/|[/*]/g, '');"),
            ("a.js", "if (/^https?:\\/\\//.test(a)) return /a*/;\nconst half = (a + b) / 2 /c/ 1;"),
            (
                "a.cpp",
                "const long long MOD = 1'000'000'007;\nconst char* url = \"https://godbolt.org\"; char a = '\"';",
            ),
            ("a.rs", "const URL: &str = \"https://a.b\";\nconst RAW: &str = r##\"// \"# /*\"##;"),
            ("a.rs", "const C: [char; 3] = ['\"', '\\u{1b}', '/'];\nfn f<'a>() {} const D: &str = \"\n//\";"),
            ("a.json", "{ \"include\": [\"e2e/**/*.ts\", \"https://a.b\"] }"),
            ("a.css", "a { background: url(\"data:image/svg+xml;x/*\"); color: #fff; }"),
            ("a.yml", "uses: \"a # b\"\nkey: a#b"),
            ("public/_headers", "/clang/*\n  Cache-Control: public"),
            ("a.md", "# Title\n\n## Part"),
            ("LICENSE", "# //"),
        ] {
            assert_eq!(lines(path, text), [0; 0], "{path}: {text}");
        }
    }

    #[test]
    fn code_inside_of_a_template_is_code() {
        let text = "a(`b ${c({ d: 1 })} e ${`f`}`)";
        let code: Vec<_> = pieces(Language::Script, text)
            .into_iter()
            .filter_map(|piece| if let Piece::Code(code) = piece { Some(code) } else { None })
            .collect();
        assert_eq!(code, ["a(", "c({ d: 1 })", ")"]);
    }

    proptest! {
        #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

        #[test]
        fn the_pieces_are_the_whole_text(text in "[ab1/*'\"`${}\\\\#r\n<!é-]{0,30}") {
            for language in LANGUAGES {
                let whole: String = pieces(language, &text).into_iter().map(Piece::text).collect();
                prop_assert_eq!(&whole, &text);
            }
        }
    }
}
