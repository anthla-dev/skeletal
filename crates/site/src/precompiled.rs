use std::collections::BTreeMap;

use serde_json::Value;
use toolchain::{ANSWERS, Order, Piece, SYSTEM};

use crate::clang::Clang;
use crate::files::Result;
use crate::recipe::{Made, Recipe};
use crate::system_files;

pub(crate) fn recipes(clang: &Clang) -> Vec<Recipe<'_>> {
    toolchain::pieces().into_iter().map(|piece| recipe(clang, piece)).chain([answers(clang)]).collect()
}

fn made_from<'a>(clang: &'a Clang, more: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    system_files::made_from(clang).into_iter().chain(more).collect()
}

fn recipe(clang: &Clang, Piece { name, args, source }: Piece) -> Recipe<'_> {
    let words = args.iter().map(String::as_str).chain(source.map(|(_, text)| text));
    let made = Made::from(name, &made_from(clang, words));
    Recipe::several(vec![made], move || {
        let source = source.map(|(file, text)| (file, text.as_bytes()));
        let given: Vec<_> = [(SYSTEM, clang.system()?)].into_iter().chain(source).collect();
        clang.run(&[Order::Tool { args, made: name.into() }], &given)
    })
}

fn answers(clang: &Clang) -> Recipe<'_> {
    let questions = toolchain::questions();
    let made = Made::from(ANSWERS, &made_from(clang, questions.iter().flatten().map(String::as_str)));
    Recipe::new(made, move || {
        let names: Vec<_> = questions.iter().map(|question| question.join(" ")).collect();
        let orders: Vec<_> = questions.into_iter().map(Order::Question).collect();
        let answers = clang.run(&orders, &[(SYSTEM, clang.system()?)])?;
        let answers = names.into_iter().zip(answers).map(|(name, answer)| Ok((name, serde_json::from_slice(&answer)?)));
        Ok(serde_json::to_vec(&answers.collect::<Result<BTreeMap<String, Value>>>()?)?)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::files_by_name;

    #[test]
    fn each_standard_has_a_header_with_exceptions_and_one_without() {
        let clang = Clang::of_version("22");
        let recipes = recipes(&clang);
        let files = files_by_name(&recipes);
        let headers = files.keys().filter(|name| name.starts_with("usr/c++")).copied();
        let names = ["usr/c++20-exceptions.pch", "usr/c++20.pch", "usr/c++23-exceptions.pch", "usr/c++23.pch"];
        assert_eq!(headers.collect::<Vec<_>>(), names);
        assert!(files["usr/c++20-exceptions.pch"].starts_with("c++20-exceptions-"));
    }

    #[test]
    fn another_compiler_makes_other_files() {
        let [now, then] = ["22", "23"].map(Clang::of_version);
        let [now, then] = [recipes(&now), recipes(&then)];
        let (now, then) = (files_by_name(&now), files_by_name(&then));
        assert_eq!(now.len(), 7);
        assert!(now.iter().all(|(name, file)| then[name] != *file));
    }
}
