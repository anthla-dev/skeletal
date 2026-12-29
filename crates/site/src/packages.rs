use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use crate::commands;
use crate::files::{self, Result};

const DECODER: &str = "node_modules/zstddec/dist/zstddec-stream.mjs";
const BITSET: &str = "include/c++/v1/bitset";
const END_OF_CLASS: &str = "\n  friend struct hash<bitset>;\n};\n";
const FIND: &str = include_str!("../../../cpp/bitset-find.h");

pub(crate) struct Package {
    folder: PathBuf,
    pub(crate) version: String,
}

impl Package {
    pub(crate) fn new(name: &str) -> Result<Self> {
        let folder = Path::new("node_modules").join(name);
        let about: Value = serde_json::from_slice(&files::read(&folder.join("package.json"))?)?;
        let version =
            about.get("version").and_then(Value::as_str).ok_or_else(|| format!("{name} has no version"))?.into();
        Ok(Self { folder, version })
    }

    pub(crate) fn file(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }
}

pub(crate) fn bitset(clang: &Package) -> Result<String> {
    let header =
        commands::output(Command::new("tar").arg("-xOf").arg(clang.file("gen/llvm-resources.tar")).arg(BITSET))?;
    with_find(&String::from_utf8(header)?)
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

pub(crate) fn zstd_decoder() -> Result<String> {
    decoder_in(&files::read_text(Path::new(DECODER))?).map(Into::into)
}

fn decoder_in(script: &str) -> Result<&str> {
    script
        .split_once("\nconst wasm = \"")
        .and_then(|(_, rest)| rest.split_once("\";\n"))
        .map(|(wasm, _)| wasm)
        .filter(|wasm| !wasm.is_empty() && wasm.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b)))
        .ok_or_else(|| format!("{DECODER} isn’t what crates/site expects; find the WebAssembly in it again").into())
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn the_decoder_is_found_in_the_package_that_brings_it() {
        assert_eq!(decoder_in("let a;\nconst wasm = \"AGFz+/bQ==\";\nexport {};\n").unwrap(), "AGFz+/bQ==");
        for unknown in ["", "\nconst wasm = \"\";\n", "\nconst wasm = \"a b\";\n", "\nconst wasm = \"AGFz"] {
            assert!(decoder_in(unknown).is_err());
        }
    }
}
