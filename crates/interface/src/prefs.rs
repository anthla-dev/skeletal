use common::text::trim;
use serde::{Deserialize, Serialize};
use terminal::DEFAULT_COMMAND;

pub(crate) const TAB_SIZES: [u32; 2] = [2, 4];
pub(crate) const FONT_SIZES: (u32, u32) = (10, 24);

const BASE_TEMPLATE: &str = "#include <bits/stdc++.h>

using namespace std;

int main() {
  ios::sync_with_stdio(false);
  cin.tie(nullptr);
  
  return 0;
}
";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[expect(clippy::struct_excessive_bools, reason = "each one is a switch in Settings")]
pub(crate) struct Prefs {
    pub(crate) autocomplete: bool,
    pub(crate) closes_brackets: bool,
    pub(crate) minimap: bool,
    pub(crate) squiggles: bool,
    pub(crate) clangd: bool,
    pub(crate) font_size: u32,
    pub(crate) tab_size: u32,
    pub(crate) template: Option<String>,
    pub(crate) compile_command: Option<String>,
}

pub(crate) fn indent(code: &str, tab_size: u32) -> String {
    let indented = code.split('\n').map(|line| {
        let spaces = line.bytes().take_while(|&byte| byte == b' ').count() / 2 * 2;
        let rest = line.get(spaces..).unwrap_or_default();
        format!("{}{rest}", " ".repeat(spaces / 2 * tab_size as usize))
    });
    indented.collect::<Vec<_>>().join("\n")
}

pub(crate) fn default_template(tab_size: u32) -> String {
    indent(BASE_TEMPLATE, tab_size)
}

fn on_one_line(text: &str) -> String {
    let mut lines: Vec<_> = text.split(['\r', '\n']).collect();
    let last = lines.pop().unwrap_or_default();
    let joined = lines.into_iter().map(|line| line.strip_suffix('\\').unwrap_or(line));
    let words: Vec<_> = joined.chain([last]).map(trim).filter(|line| !line.is_empty()).collect();
    words.join(" ").replace(char::is_control, " ")
}

impl Prefs {
    pub(crate) fn new(font_size: u32) -> Self {
        Self {
            autocomplete: false,
            closes_brackets: true,
            minimap: false,
            squiggles: true,
            clangd: false,
            font_size,
            tab_size: 2,
            template: None,
            compile_command: None,
        }
    }

    pub(crate) fn starting_code(&self) -> String {
        self.template.clone().unwrap_or_else(|| default_template(self.tab_size))
    }

    pub(crate) fn compile_command(&self) -> String {
        let command = on_one_line(self.compile_command.as_deref().unwrap_or_default());
        if command.is_empty() { on_one_line(DEFAULT_COMMAND) } else { command }
    }
}

pub(crate) fn start_position(code: &str) -> Option<(u32, u32)> {
    let is_indentation = |line: &str| !line.is_empty() && trim(line).is_empty();
    let (line, blank) = (1..).zip(code.split('\n')).find(|(_, line)| is_indentation(line))?;
    Some((line, (1..).zip(blank.chars()).last()?.0 + 1))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const WHOLE_COMMAND: &str = "g++ -std=c++20 -O2 -Wall -Wextra -Wshadow -DLOCAL -D_GLIBCXX_DEBUG \
                                 -fsanitize=address,undefined -g main.cpp -o main";

    #[test]
    fn the_template_is_indented_by_two_spaces_and_has_a_line_for_the_code() {
        let code = Prefs::new(14).starting_code();
        let lines: Vec<_> = code.split('\n').collect();
        assert_eq!(lines[..5], ["#include <bits/stdc++.h>", "", "using namespace std;", "", "int main() {"]);
        assert_eq!(lines[5..], ["  ios::sync_with_stdio(false);", "  cin.tie(nullptr);", "  ", "  return 0;", "}", ""]);
    }

    #[test]
    fn the_cursor_starts_at_the_end_of_the_first_line_that_is_only_indentation() {
        for (code, expected) in [
            (&*default_template(2), Some((8, 3))),
            (&default_template(4), Some((8, 5))),
            ("int main() {\n\n}\n", None),
            ("  \nint main() {}\n", Some((1, 3))),
            ("a\n \nb\n", Some((2, 2))),
        ] {
            assert_eq!(start_position(code), expected, "{code:?}");
        }
    }

    #[test]
    fn a_problem_starts_from_the_template_of_the_visitor_or_the_one_for_the_tab_size() {
        let mut prefs = Prefs::new(14);
        prefs.tab_size = 4;
        assert!(prefs.starting_code().contains("\n    cin.tie(nullptr);\n    \n"));
        for template in ["", "int main() {}\n"] {
            prefs.template = Some(template.into());
            assert_eq!(prefs.starting_code(), template);
        }
    }

    #[test]
    fn only_pairs_of_spaces_at_the_start_of_a_line_are_indentation() {
        assert_eq!(indent("  a  b\n   c\n\td\n    e", 4), "    a  b\n     c\n\td\n        e");
    }

    #[test]
    fn the_command_is_the_usual_one_until_another_is_set() {
        let command = |command: Option<&str>| {
            Prefs { compile_command: command.map(Into::into), ..Prefs::new(14) }.compile_command()
        };
        for blank in [None, Some(""), Some(" \n\t\n")] {
            assert_eq!(command(blank), WHOLE_COMMAND);
        }
        for (given, expected) in [
            ("g++ main.cpp", "g++ main.cpp"),
            ("  g++ -O2 \\\n\t-Wall\r\n\nmain.cpp  -o main\n", "g++ -O2 -Wall main.cpp  -o main"),
            ("g++ main.cpp -DNAME=a\\ b", "g++ main.cpp -DNAME=a\\ b"),
            ("g++\tmain.cpp\x03\x1b[A\x7f -g\r", "g++ main.cpp  [A  -g"),
        ] {
            assert_eq!(command(Some(given)), expected);
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

        #[test]
        fn the_command_is_one_line_with_nothing_the_terminal_would_take_for_a_key(command in "[ a-z\\\\\\t\\r\\n\\x00\\x1bé]{0,40}") {
            let shown = Prefs { compile_command: Some(command), ..Prefs::new(14) }.compile_command();
            prop_assert!(!shown.is_empty() && !shown.contains(char::is_control), "{shown:?}");
        }
    }
}
