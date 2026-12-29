use explorer::Standard;

use crate::clang;
use crate::files::Result;
use crate::hash::named;
use crate::recipe::{Made, Recipe};

const HEADER: &str = include_str!("../../../cpp/stdc++.h");
const FAST_IO: &str = include_str!("../../../cpp/fast-io.cpp");
const FAST_IO_FLAGS: &str = include_str!("../../../cpp/fast-io.flags.json");
const EXCEPTIONS: &str = include_str!("../../../cpp/exceptions.cpp");
const EXCEPTION_FLAGS: &str = include_str!("../../../cpp/exceptions.flags.json");

pub(crate) struct Compiler<'a> {
    pub(crate) version: &'a str,
    pub(crate) bitset: &'a str,
}

impl<'a> Compiler<'a> {
    pub(crate) fn headers(&self) -> Result<Vec<Recipe<'a>>> {
        let with_exceptions = flags(EXCEPTION_FLAGS)?;
        let kinds = [("", &["-fno-exceptions"][..]), (" with exceptions", &with_exceptions)];
        let recipes = Standard::ALL
            .into_iter()
            .rev()
            .flat_map(|standard| kinds.map(|(kind, exceptions)| self.header(standard.name(), kind, exceptions)));
        Ok(recipes.collect())
    }

    fn header(&self, standard: &'static str, kind: &str, exceptions: &[&'static str]) -> Recipe<'a> {
        let Self { version, bitset } = *self;
        let flags =
            [&["-O2"], exceptions, &["-I.", "-fpch-instantiate-templates", "-Xclang", "-fno-pch-timestamp"]].concat();
        let name = format!("{standard}{kind}");
        let recipe = [&[version, standard], &flags[..], &[HEADER, bitset]].concat();
        let file = named(&format!("stdc++-{}.pch", name.replace(' ', "-")), &recipe);
        Recipe::new(Made { name, file: file.clone() }, move || {
            let standard = format!("-std={standard}");
            let args = [&["-x", "c++-header", "bits/stdc++.h", "-o", &file, &standard], &flags[..]].concat();
            clang::run("clang++", &args, &[("bits/stdc++.h", HEADER.as_bytes()), ("bitset", bitset.as_bytes())], &file)
        })
    }

    pub(crate) fn fast_io(&self) -> Result<Recipe<'a>> {
        Ok(self.object("fast-io", FAST_IO, flags(FAST_IO_FLAGS)?))
    }

    pub(crate) fn exceptions(&self) -> Result<Recipe<'a>> {
        let flags = [&["-c", "-O2", "-std=c++23"], &flags(EXCEPTION_FLAGS)?[..]].concat();
        Ok(self.object("exceptions", EXCEPTIONS, flags))
    }

    fn object(&self, name: &str, source: &'static str, flags: Vec<&'static str>) -> Recipe<'a> {
        let (from, to) = (format!("{name}.cpp"), format!("{name}.o"));
        let made = Made::from(&to, &[&[self.version], &flags[..], &[source]].concat());
        Recipe::new(made, move || {
            let args = [&[&*from, "-o", &to], &flags[..]].concat();
            clang::run("clang++", &args, &[(&from, source.as_bytes())], &to)
        })
    }
}

fn flags(list: &'static str) -> Result<Vec<&'static str>> {
    Ok(serde_json::from_str(list)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::files_by_name;

    fn files(version: &str, bitset: &str) -> Vec<String> {
        let compiler = Compiler { version, bitset };
        let objects = [compiler.fast_io().unwrap(), compiler.exceptions().unwrap()];
        let recipes = compiler.headers().unwrap().into_iter().chain(objects);
        recipes.flat_map(|recipe| recipe.makes).map(|made| made.file).collect()
    }

    #[test]
    fn each_standard_has_a_header_with_exceptions_and_one_without() {
        let headers = Compiler { version: "22", bitset: "" }.headers().unwrap();
        let files = files_by_name(&headers);
        let names: Vec<_> = files.keys().copied().collect();
        assert_eq!(names, ["c++20", "c++20 with exceptions", "c++23", "c++23 with exceptions"]);
        assert!(files["c++20 with exceptions"].starts_with("stdc++-c++20-with-exceptions-"));
    }

    #[test]
    fn another_compiler_or_bitset_makes_other_files() {
        let changed =
            |others: Vec<String>| files("22", "a").iter().zip(&others).filter(|(now, then)| now != then).count();
        assert_eq!(changed(files("22", "a")), 0);
        assert_eq!(changed(files("23", "a")), 6);
        assert_eq!(changed(files("22", "b")), 4);
    }
}
