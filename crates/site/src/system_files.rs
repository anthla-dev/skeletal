use std::process::Command;

use toolchain::SYSTEM;

use crate::clang::Clang;
use crate::commands;
use crate::files::{self, Result, WorkFolder};
use crate::packages::Package;
use crate::recipe::{Made, Recipe};

const PACKED: &str = "gen/llvm-resources.tar";
const HEADERS: &str = "include/";
const HEADER_FOLDERS: [&str; 2] = ["c++/v1/", "wasm32-wasip1/"];
const LIBRARIES: [&str; 4] = [
    "lib/wasm32-unknown-wasip1/libclang_rt.builtins.a",
    "lib/wasm32-wasip1/crt1-command.o",
    "lib/wasm32-wasip1/libc-printscan-long-double.a",
    "lib/wasm32-wasip1/libc.a",
];
const EVERYTHING: &str = "include/bits/stdc++.h";
const STDCXX_H: &str = include_str!("../../../cpp/stdc++.h");
const BITSET: &str = "include/c++/v1/bitset";
const END_OF_CLASS: &str = "\n  friend struct hash<bitset>;\n};\n";
const FIND: &str = include_str!("../../../cpp/bitset-find.h");

pub(crate) fn made_from(clang: &Clang) -> Vec<&str> {
    [&[clang.version(), STDCXX_H, FIND], &HEADER_FOLDERS[..], &LIBRARIES].concat()
}

pub(crate) fn recipe(clang: &Clang) -> Recipe<'_> {
    Recipe::new(Made::folder(SYSTEM, &made_from(clang)), || clang.system().map(Vec::from))
}

pub(crate) fn collect(clang: &Package) -> Result<Vec<u8>> {
    let work = WorkFolder::new()?;
    commands::output(Command::new("tar").arg("-xf").arg(clang.file(PACKED)).arg("-C").arg(work.as_ref()))?;
    let mut files = files::tree(work.as_ref(), is_needed)?;
    let bitset = files.get(BITSET).ok_or_else(|| format!("{PACKED} has no {BITSET}"))?;
    files.insert(BITSET.into(), with_find(str::from_utf8(bitset)?)?.into());
    files.insert(EVERYTHING.into(), STDCXX_H.into());
    Ok(toolchain::bundle(&files)?)
}

fn is_needed(path: &str) -> bool {
    let is_needed_header =
        |path: &str| !path.contains('/') || HEADER_FOLDERS.iter().any(|folder| path.starts_with(folder));
    LIBRARIES.contains(&path) || path.strip_prefix(HEADERS).is_some_and(is_needed_header)
}

fn with_find(header: &str) -> Result<String> {
    match header.split(END_OF_CLASS).collect::<Vec<_>>()[..] {
        [start, end] => Ok([start, "\n\n", FIND, END_OF_CLASS, end].concat()),
        _ => Err(format!(
            "{BITSET} in @yowasp/clang isn’t what crates/site expects; find the end of its bitset class again"
        )
        .into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_a_program_can_use_is_taken() {
        for needed in ["include/immintrin.h", "include/c++/v1/__algorithm/sort.h", "include/wasm32-wasip1/stdio.h"] {
            assert!(is_needed(needed), "{needed}");
        }
        for not_needed in ["include/cuda_wrappers/new", "lib/wasm32-wasip1/libc++.a", "share/libc++/v1/std.cppm"] {
            assert!(!is_needed(not_needed), "{not_needed}");
        }
        assert!(LIBRARIES.into_iter().all(is_needed));
    }

    #[test]
    fn a_bitset_gets_the_searches_that_gcc_has_at_the_end_of_its_class() {
        let header = with_find("class bitset {\n  friend struct hash<bitset>;\n};\nrest\n").unwrap();
        assert!(header.starts_with("class bitset {\n\npublic:\n"));
        assert!(header.contains("_Find_next(size_t __prev)"));
        assert!(header.ends_with("  }\n\n  friend struct hash<bitset>;\n};\nrest\n"));
        for unknown in ["class bitset {};\n", &END_OF_CLASS.repeat(2)] {
            assert!(with_find(unknown).unwrap_err().to_string().contains("find the end of its bitset class again"));
        }
    }
}
