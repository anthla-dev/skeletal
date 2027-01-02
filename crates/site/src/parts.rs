use std::ops::Range;

use crate::clang::Clang;
use crate::files::{self, Result};
use crate::profile::Profile;
use crate::recipe::{Made, Recipe};

macro_rules! sources {
    ($($name:literal),*) => { [$(($name, include_str!(concat!("../../rewrite/src/", $name, ".rs")))),*] };
}

const SPLIT_BY: [(&str, &str); 7] = sources!["code", "index", "instructions", "module", "patch", "reader", "split"];
const BYTES_IN_MAIN: usize = 26_000_000;

pub(crate) fn recipe(clang: &Clang) -> Result<Recipe<'_>> {
    let profile = Profile::read_text()?;
    let recipe: Vec<_> = [clang.version(), &profile, include_str!("parts.rs")]
        .into_iter()
        .chain(SPLIT_BY.map(|(_, source)| source))
        .collect();
    let [main, data, rest] = ["clang.wasm", "clang-data.wasm", "clang-rest.wasm"].map(|name| Made::from(name, &recipe));
    Ok(Recipe::several(vec![main.unpacked(), data, rest], move || {
        let module = files::read(&clang.file())?;
        let used = Profile::parse(&profile)?.used_by(clang.version())?;
        let parts = rewrite::function_sizes(&module).and_then(|sizes| {
            let often = with_small_gaps(used, &sizes, BYTES_IN_MAIN);
            rewrite::split(&module, &often)
        });
        let parts = parts.map_err(|problem| format!("Clang can't be split: {problem:?}"))?;
        Ok(vec![parts.main, parts.data, parts.rest])
    }))
}

fn with_small_gaps(mut used: Vec<bool>, sizes: &[usize], most: usize) -> Vec<bool> {
    let bytes = |functions: Range<usize>| sizes.get(functions).unwrap_or_default().iter().sum::<usize>();
    let mut left = most;
    let mut gaps = Vec::new();
    let mut start = 0;
    for run in used.chunk_by(PartialEq::eq) {
        let functions = start..start + run.len();
        start = functions.end;
        if run.first() == Some(&true) {
            left = left.saturating_sub(bytes(functions));
        } else {
            gaps.push((bytes(functions.clone()), functions));
        }
    }
    gaps.sort_by_key(|(bytes, _)| *bytes);
    for (bytes, functions) in gaps {
        let Some(after) = left.checked_sub(bytes) else { break };
        left = after;
        used.get_mut(functions).unwrap_or_default().fill(true);
    }
    used
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_smallest_gaps_between_used_functions_are_filled_while_there_is_room() {
        let filled = |most: usize| {
            let used = "-x---x-x--".chars().map(|sign| sign == 'x').collect();
            let sizes = [5, 10, 1, 1, 2, 10, 7, 10, 2, 1];
            let filled = with_small_gaps(used, &sizes, most);
            filled.iter().map(|&is_used| if is_used { 'x' } else { '-' }).collect::<String>()
        };
        assert_eq!(filled(0), "-x---x-x--");
        assert_eq!(filled(32), "-x---x-x--");
        assert_eq!(filled(33), "-x---x-xxx");
        assert_eq!(filled(37), "-xxxxx-xxx");
        assert_eq!(filled(48), "xxxxxx-xxx");
        assert_eq!(filled(49), "xxxxxxxxxx");
    }

    #[test]
    fn another_compiler_or_another_profile_makes_other_files() {
        let file = |version: &str| recipe(&Clang::of_version(version)).unwrap().makes.remove(0).file;
        assert!(file("22").starts_with("clang-"));
        assert_eq!(file("22"), file("22"));
        assert_ne!(file("22"), file("23"));
    }

    #[test]
    fn the_files_are_named_after_all_the_code_that_splits_clang() {
        for (name, source) in SPLIT_BY {
            for used in source.lines().filter_map(|line| line.strip_prefix("use crate::")?.split("::").next()) {
                assert!(SPLIT_BY.iter().any(|(there, _)| *there == used), "{name}.rs uses {used}.rs");
            }
        }
    }
}
