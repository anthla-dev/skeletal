use common::files::without_dot_slash;
use serde::Serialize;

use crate::lexer::{Lexer, Token};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
#[expect(clippy::struct_excessive_bools, reason = "each one answers a question of its own")]
pub struct Facts {
    pub includes: Vec<String>,
    pub uses_exceptions: bool,
    pub uses_testlib: bool,
    pub uses_pb_ds: bool,
    pub starts_with_standard_headers: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Start {
    Looking,
    AtInclude,
    AtPragma,
    AtGccPragma,
    InIgnoredPragma,
    Decided,
}

impl Start {
    fn after(self, token: Token) -> (Self, bool) {
        match (self, token) {
            (Self::Looking, Token::Directive("include")) => (Self::AtInclude, false),
            (Self::Looking, Token::Directive("pragma")) => (Self::AtPragma, false),
            (Self::AtInclude, Token::Header { name, quoted }) => (Self::Decided, brings_standard_headers(name, quoted)),
            (Self::AtPragma, Token::Word("GCC")) => (Self::AtGccPragma, false),
            (Self::AtPragma, Token::Word("comment"))
            | (Self::AtGccPragma, Token::Word("optimize" | "target" | "push_options")) => {
                (Self::InIgnoredPragma, false)
            }
            (Self::InIgnoredPragma, Token::EndOfDirective) => (Self::Looking, false),
            (Self::InIgnoredPragma, _) => (Self::InIgnoredPragma, false),
            _ => (Self::Decided, false),
        }
    }
}

fn is_testlib(name: &str) -> bool {
    without_dot_slash(name) == "testlib.h"
}

fn is_pb_ds(name: &str) -> bool {
    name.starts_with("ext/pb_ds/") || name == "bits/extc++.h"
}

fn brings_standard_headers(name: &str, quoted: bool) -> bool {
    is_testlib(name) || (!quoted && (name == "bits/stdc++.h" || is_pb_ds(name)))
}

pub fn facts(source: &str) -> Facts {
    let mut facts = Facts::default();
    let mut start = Start::Looking;
    for token in Lexer::new(source) {
        if start != Start::Decided {
            (start, facts.starts_with_standard_headers) = start.after(token);
        }
        match token {
            Token::Header { name, quoted } => {
                facts.uses_testlib |= is_testlib(name);
                facts.uses_pb_ds |= is_pb_ds(name);
                if quoted {
                    facts.includes.push(without_dot_slash(name).into());
                }
            }
            Token::Word("try" | "catch" | "throw") => facts.uses_exceptions = true,
            _ => {}
        }
    }
    facts
}

pub fn included(source: &str, text_of: impl Fn(&str) -> Option<String>) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    let mut names = facts(source).includes;
    names.reverse();
    while let Some(name) = names.pop() {
        if found.iter().any(|(known, _)| *known == name) {
            continue;
        }
        if let Some(text) = text_of(&name) {
            names.extend(facts(&text).includes.into_iter().rev());
            found.push((name, text));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exceptions_are_seen_in_code_and_nowhere_else() {
        for source in [
            "int main() { try { f(); } catch (...) {} }",
            "void f() throw();",
            "int x = 1'000'000; void f() { throw x; }",
            "char c = '\"'; void f() { throw c; }",
            "// a comment\nvoid f() { throw 1; } // try",
            "auto s = R\"x(a \" b)x\"; void f() { throw s; }",
            "switch (c) { case'a': throw 1; }",
            "auto c = u8'\"'; void f() { throw c; }",
            "#define FAIL throw 1",
        ] {
            assert!(facts(source).uses_exceptions, "{source}");
        }
        for source in [
            "int main() {}",
            "// try all subsets, and catch mistakes",
            "/* throw\n   away */ int main() {}",
            "// one line \\\n try the next",
            "const char* s = \"try again \\\" throw\";",
            "auto s = R\"(catch)\";",
            "auto s = R\"x(a )\" try )x\";",
            "int try_count, retry, catcher, throws;",
        ] {
            assert!(!facts(source).uses_exceptions, "{source}");
        }
    }

    #[test]
    fn included_files_are_named_without_dot_slash_and_not_from_comments_or_strings() {
        let source = "#include \"a.h\"\n  #  include \"./b.h\"\n#include <vector>\n// #include \"c.h\"\n/*\n#include \"d.h\"\n*/\nauto s = R\"(\n#include \"e.h\"\n)\";";
        assert_eq!(facts(source).includes, ["a.h", "b.h"]);
    }

    #[test]
    fn files_included_by_included_files_are_found_once_even_in_a_circle() {
        let text_of = |name: &str| {
            let text = match name {
                "a.h" => "#include \"b.h\"\n#include \"a.h\"\n#include \"none.h\"\n",
                "b.h" => "#include \"./a.h\"\n",
                "c.h" => "",
                _ => return None,
            };
            Some(text.into())
        };
        let found = included("#include \"a.h\"\n#include \"c.h\"\n#include \"b.h\"\n", text_of);
        assert_eq!(found.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["a.h", "b.h", "c.h"]);
        assert_eq!(included("int x;", text_of).len(), 0);
    }

    #[test]
    fn libraries_that_come_with_the_site_are_recognised() {
        assert!(facts("#include \"testlib.h\"\n").uses_testlib);
        assert!(facts("  # include <testlib.h>\n").uses_testlib);
        assert!(facts("#include \"./testlib.h\"\n").uses_testlib);
        assert!(!facts("// #include \"testlib.h\"\n#include \"mytestlib.h\"\n").uses_testlib);
        assert!(facts("#include <bits/stdc++.h>\n#include <ext/pb_ds/assoc_container.hpp>\n").uses_pb_ds);
        assert!(facts("  # include <bits/extc++.h>\n").uses_pb_ds);
        assert!(!facts("// #include <ext/pb_ds/tree_policy.hpp>\n#include <ext/rope>\n").uses_pb_ds);
    }

    #[test]
    fn the_precompiled_header_fits_when_nothing_before_the_include_changes_its_meaning() {
        for source in [
            "#include <bits/stdc++.h>\nusing namespace std;\n",
            "\u{FEFF}\n\n  // A. Watermelon\n/* author */\n#  include<bits/stdc++.h>\n",
            "#include <bits/stdc++.h> // everything\n",
            "#include \"testlib.h\"\nusing namespace std;\n",
            "// checker\n#include <testlib.h>\n",
            "#include <ext/pb_ds/assoc_container.hpp>\n#include <bits/stdc++.h>\n",
            "#include <bits/extc++.h>\n",
            "#pragma GCC optimize(\"O3,unroll-loops\")\n#pragma GCC target(\"avx2,popcnt\")\n#include <bits/stdc++.h>\n",
            "# pragma comment(linker, \"/STACK:256000000\")\r\n#include <bits/stdc++.h>\n",
            "/* a \\\n b */\n#include <bits/stdc++.h>\n",
            "#pragma GCC optimize(\"O3\") \\\n spliced\n#include <bits/stdc++.h>\n",
        ] {
            assert!(facts(source).starts_with_standard_headers, "{source}");
        }
        for source in [
            "",
            "int x;\n",
            "#include \"mytestlib.h\"\n",
            "#include <ext/rope>\n",
            "#pragma GCC optimize(\"O3\") \\\n#include <bits/stdc++.h>\n",
            "#pragma GCC optimize(\"O3\")",
            "#define _GLIBCXX_DEBUG\n#include <bits/stdc++.h>\n",
            "#pragma GCC poison printf\n#include <bits/stdc++.h>\n",
            "#pragma pack(1)\n#include <bits/stdc++.h>\n",
            "#pragma GCC optimized\n#include <bits/stdc++.h>\n",
            "#include <iostream>\n#include <bits/stdc++.h>\n",
            "#include \"bits/stdc++.h\"\n",
            "// note \\\n#include <bits/stdc++.h>\n",
            "// note \\  \r\n#include <bits/stdc++.h>\n",
            "/* #include <bits/stdc++.h>\n",
        ] {
            assert!(!facts(source).starts_with_standard_headers, "{source}");
        }
    }
}
