use conventions::{Language, lines_with_comments};

use crate::{assert_none, files, read};

#[test]
fn names_types_and_tests_carry_the_meaning_and_not_comments() {
    let files = files();
    assert!(files.iter().any(|path| path == "crates/conventions/tests/repository/comments.rs"));
    let mut found = Vec::new();
    for path in files {
        match Language::of(&path) {
            Some(Language::Unread) => {}
            Some(language) => {
                let lines = lines_with_comments(language, &read(&path));
                found.extend(lines.into_iter().map(|line| format!("{path}:{line} has a comment")));
            }
            None => {
                found.push(format!("{path} is of a kind that crates/conventions/src/language.rs does not know yet"));
            }
        }
    }
    assert_none(&found, "Say it with a name, a type or a test, or in docs/how-it-works.md if it is a reason:");
}
